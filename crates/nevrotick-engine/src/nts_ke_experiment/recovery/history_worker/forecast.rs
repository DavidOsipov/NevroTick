// SPDX-License-Identifier: GPL-2.0-only
//! Exercise earned and retained forecasts on the actual ordered worker.
//! Check the original series under guard, then read only historical results.
//! The controlled clock and declarations confer no authority to synchronize.

use std::cell::Cell;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use time_core::FixtureForecastWitness::{Renewed, Retained};
use time_core::{FixtureConditionedCombination, FixtureOperatorSupport, FixturePositionRole};
use time_domain::MonotonicNs;

use crate::nts_ke_experiment::managed_preview::CatalogueRead;
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport,
    ManagedProtectedSeriesReport, ProtectedAgreementKind, ProtectedHistoryError,
    ProtectedOperatorObservation,
};

use super::{
    Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner, MODEL_AGE_NS, PassCalculation,
    PassDecision, PassProbe, PassTrial, ProcessAdmission, RateSample, RefreshSample, RefreshTrial,
    ReturnTrial, SourceConfigurationSnapshot, SourcePolicyAuthority, WorkerSlot, assert_coordinate,
    check_collected_series, check_fresh_jobs, check_pass_jobs, check_refresh_gates,
    check_renewal_slots, operator_catalogue, pass_leases, read_refresh, run_refresh,
};

/// Independent declarations at the original close and after confirmed movement.
#[derive(Clone, Copy)]
pub(super) enum ExpectedClock {
    Original,
    Replacement,
}

/// Compare the readback with the actual principal captured before selection.
/// # Panics
/// Match the original context, identity, exact midpoint, phase and peer distance.
pub(super) fn check_row(row: &time_core::ExactObservationRow, source: &RateSample) {
    assert_eq!(row.context(), source.row.context);
    assert_eq!(row.observation_key(), source.row.key);
    let same_midpoint: bool = row.reference_whole_ns() == source.row.midpoint_ns;
    assert!(same_midpoint, "admitted midpoint changed");
    assert_eq!(row.reference_half(), source.row.half);
    let same_phase: bool = row.corrected_phase_numerator() == source.row.phase;
    assert!(same_phase, "admitted phase changed");
    assert_eq!(
        row.peer_distance_seconds().to_bits(),
        source.row.peer_distance_bits
    );
}

/// Compare a closed reference with the principal captured before the projection
/// locks, independently of the optional rate model and its own admission.
/// # Errors
/// Reject missing evidence or a closing instant before the original capture.
/// # Panics
/// Require the exact selected input, chart, round and age only when earned.
pub(super) fn check_emission(
    decision: &ProtectedOperatorObservation,
    round: NonZeroU64,
    earned: Option<&RateSample>,
    clock: ExpectedClock,
) -> Result<(), Failure> {
    let Some(source) = earned else {
        assert!(decision.emission().is_none());
        return Ok(());
    };
    let reference: &time_core::FixtureConditionedEmission =
        decision.emission().ok_or(Failure::Control)?;
    assert_eq!(reference.emitted_round(), round);
    check_row(reference.newest_row(), source);
    assert_coordinate(reference.received_at(), source.received);
    assert_coordinate(reference.projected_at(), source.at);
    let close: MonotonicNs = decision.closing_coordinate();
    assert_coordinate(reference.closed_at(), close);
    let age: u64 = close
        .nanoseconds()
        .checked_sub(source.received.nanoseconds())
        .ok_or(Failure::Control)?;
    assert_eq!(reference.evidence_age().nanoseconds(), age);
    let frames: time_core::FixtureChartFrames = reference.frames();
    let expected: [u64; 4] = match clock {
        ExpectedClock::Original => [11, 23, 31, 37],
        ExpectedClock::Replacement => [43, 47, 53, 59],
    };
    assert_eq!(
        [
            frames.source_frame().get(),
            frames.source_generation().get(),
            frames.target_frame().get(),
            frames.target_generation().get(),
        ],
        expected
    );
    let domain: time_core::FixtureChartDomain = reference.domain();
    assert_coordinate(domain.start(), MonotonicNs::new(0));
    assert_coordinate(domain.common_reference(), MonotonicNs::new(0));
    assert_coordinate(domain.end(), MonotonicNs::new(1 << 53));
    Ok(())
}

/// The original gap prevents the fourth agreeing vote until job six
/// or eight, depending on its position in the acquired population.
/// # Errors
/// Require a scored observation and support on every newly earned estimate.
/// # Panics
/// Distinguish an unavailable choice from a retained or newly earned one.
pub(super) fn check_seed_gap(
    decision: &ProtectedOperatorObservation,
    replaced: usize,
    staged: Option<FixtureOperatorSupport>,
    bounds: (i64, i64),
    restored: usize,
    learn: bool,
    working: u8,
) -> Result<(), Failure> {
    use time_core::FixturePrincipalOutcomeKind::{
        ReferenceReady, RetainedWithoutNewEstimate, Unavailable,
    };
    assert!(decision.combination_requested() && decision.principal_requested());
    assert!(decision.operator_support().is_none());
    assert_eq!(decision.frequency().is_some(), learn);
    if let Some(model) = decision.frequency() {
        if replaced < restored {
            assert_eq!(
                model.forecast().err(),
                Some(time_core::FixtureFrequencyError::NoModel)
            );
            assert!(model.closing_forecast().is_none());
        } else {
            let closed: time_core::FixtureConditionedForecast =
                model.closing_forecast().ok_or(Failure::Control)?;
            assert_eq!(closed.evaluated_at(), decision.closing_coordinate());
            if replaced == restored {
                assert_eq!(
                    closed.emitted_round().get(),
                    u64::try_from(restored + 1)
                        .map_err(|_: std::num::TryFromIntError| Failure::Control)?
                );
                assert!(model.forecast_difference().is_none());
            }
        }
    }
    let update: &time_core::FixtureReferenceUpdate =
        decision.reference_update().ok_or(Failure::Control)?;
    assert_eq!(update.updated_position(), replaced.checked_sub(1));
    if replaced < restored {
        assert_eq!(update.kind(), Unavailable);
        assert!(decision.emission().is_none());
        assert!(
            update.principal_position().is_none()
                && update.estimate().is_none()
                && staged.is_none()
        );
        return Ok(());
    }
    let principal: usize = update.principal_position().ok_or(Failure::Control)?;
    assert!(matches!(principal, 0 | 1 | 2 | 4));
    if let Some(estimate) = update.estimate() {
        assert_eq!(update.kind(), ReferenceReady);
        let earned: &time_core::FixtureConditionedEmission =
            decision.emission().ok_or(Failure::Control)?;
        assert_eq!(
            earned.emitted_round().get(),
            u64::try_from(replaced + 1).map_err(|_: std::num::TryFromIntError| Failure::Control)?
        );
        assert_coordinate(earned.closed_at(), decision.closing_coordinate());
        assert_eq!(estimate.principal_position(), principal);
        assert_eq!(estimate.statuses().len(), 5);
        let support: FixtureOperatorSupport =
            estimate.operator_support().ok_or(Failure::Control)?;
        assert_eq!(Some(support), staged);
        assert_eq!(support.working(), working);
        assert_eq!(
            support.budget(),
            time_core::FixtureOperatorFaultBudget::OneFault
        );
        assert!(
            support.bounds_q33() == Some(bounds),
            "scored return changed support"
        );
    } else {
        assert!(replaced > restored && staged.is_none());
        assert_eq!(update.kind(), RetainedWithoutNewEstimate);
        assert!(decision.emission().is_none());
    }
    Ok(())
}

/// Give a third operator a vote during replacement of the first two.
/// Its untouched series still supports agreement when position one earns
/// a model. Replacing position two afterwards must not repeat that credit.
/// # Errors
/// Preserve fixture, collection, closing and report failures.
/// # Panics
/// Require the same worker, historical series and renewal order throughout.
pub(super) fn retained_supporter() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    trio(None, (&SLOT, &CLAIM))
}

/// Each edge has a separate worker and admission. Keep a reference-only
/// revision failure distinct from the original expiry controls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClosingTrial {
    /// Every lease still reports 23. Only the receiving chart declares 24.
    CrossedReference,
    Return,
    RequireThree,
    /// The retained third slot also observed a time after projection.
    AdvancedFloor,
    WithdrawExpired,
    LateClose,
    Replacement(u8),
}

/// A valid scored seed must still agree with the reference chart.
/// # Errors
/// Reject a wrong preparation, any early refusal or incomplete retirement.
#[test]
fn history_worker_requires_reference_revision() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    trio(Some(ClosingTrial::CrossedReference), (&SLOT, &CLAIM))
}

/// Exercise projection expiry on the scored consumer, including the
/// original policy, mapping, worker, debit and retirement observations.
/// # Errors
/// Preserve the first missed setup, invocation or readback.
pub(super) fn scored_expiry() -> Result<(), Failure> {
    const CASES: [ClosingTrial; 7] = [
        ClosingTrial::Return,
        ClosingTrial::RequireThree,
        ClosingTrial::AdvancedFloor,
        ClosingTrial::WithdrawExpired,
        ClosingTrial::LateClose,
        ClosingTrial::Replacement(2),
        ClosingTrial::Replacement(3),
    ];
    static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
    static CLAIMS: [ProcessAdmission; CASES.len()] =
        [const { ProcessAdmission::new() }; CASES.len()];
    for (case, owners) in CASES.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        trio(Some(case), owners)?;
    }
    Ok(())
}

/// Bind the same three original groups and six authenticated pulse
/// series. Change only the nominated mapping end and the tested edge.
/// # Errors
/// Preserve failures before any scored outcome.
fn trio(
    case: Option<ClosingTrial>,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33])?;
    let clock: Arc<HistoryClock> = if case == Some(ClosingTrial::CrossedReference) {
        super::super::persistent_source::history_clock_on_mapping(24)?
    } else {
        super::super::persistent_source::history_clock()?
    };
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    // The three pulse packets set strata seven, two and seven. This
    // keeps a positive rate deviation on each contributor.
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(time_core::FixtureOperatorFaultBudget::NoFaults),
    };
    let end: Instant = start.checked_add(super::AGE / 4).ok_or(Failure::Deadline)?;
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    let mut next: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    // The mapping for position zero or two has the same forward
    // calendar. Position one's backward-pulse declaration stays intact.
    if let Some(edge) = case
        && edge != ClosingTrial::CrossedReference
    {
        let index: usize = if matches!(edge, ClosingTrial::Replacement(_)) {
            0
        } else {
            2
        };
        let original: &SourceConfigurationSnapshot = &positions[index];
        let lease: Option<HistoryMappingLease> =
            pass_leases(std::slice::from_ref(original), &clock, start..end, request)?
                .pop()
                .ok_or(Failure::Control)?;
        if index == 0 {
            next[index] = lease;
        } else {
            leases[index] = lease;
        }
    }
    let issuers: Vec<Arc<HistoryMappingOwner>> = leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    let later: Vec<Arc<HistoryMappingOwner>> = next
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect();
    leases.extend(next);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        request,
        PassDecision::Compare(match case {
            Some(ClosingTrial::RequireThree | ClosingTrial::AdvancedFloor) => 3,
            Some(ClosingTrial::Replacement(q)) => q,
            _ => 2,
        }),
        cutoff,
    );
    probe.frequency = true;
    match case {
        None => run_refresh(
            &probe,
            RefreshTrial::ThirdWitness,
            leases,
            &later,
            owners,
            None,
        ),
        Some(edge) => edge.run(&probe, leases, &later, end, owners),
    }
}

impl ClosingTrial {
    /// Run the measured seed, then change one projection or closing edge.
    /// Only the return case continues after the controlled instant. Wait
    /// there before taking the locks so the next real job can honor its floor.
    /// # Errors
    /// Propagate a missing original history or a failed submission.
    /// # Panics
    /// Require the expected inputs, guarded effect and complete retirement.
    fn run(
        self,
        probe: &PassProbe<'_>,
        leases: Vec<Option<HistoryMappingLease>>,
        later: &[Arc<HistoryMappingOwner>],
        end: Instant,
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        let last: Instant = end
            .checked_sub(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        let mut projected: usize = 0;
        let mut closed: usize = 0;
        let committed: Cell<usize> = Cell::new(0);
        let mut staged: Vec<Option<FixtureConditionedCombination>> = Vec::new();
        let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
            owners,
            Some(ReturnTrial::Refresh(RefreshTrial::ThirdWitness)),
            leases,
            Some(&|report: &ProtectedOperatorObservation,
                   terminal: Option<
                crate::nts_ke_experiment::managed_preview::ReferenceTurn<'_, '_>,
            >|
             -> () {
                // A clock observation alone does not establish custody at commit.
                let prefix: usize = committed.get();
                check_refresh_gates(probe, later, prefix, true);
                assert_eq!(report.emission().is_some(), matches!(prefix, 0 | 2));
                assert_eq!(terminal.is_some(), prefix == 3);
                if let Some(input) = terminal
                    .and_then(crate::nts_ke_experiment::managed_preview::ReferenceTurn::initial)
                {
                    assert!(input.emission().is_none());
                    assert_eq!(input.frequency(), report.frequency());
                    assert_eq!(input.closed_at(), report.closing_coordinate());
                }
                committed.set(prefix + 1);
            }),
            &mut |read: CatalogueRead| -> Instant {
                let closing: bool = read == CatalogueRead::Closing;
                assert_eq!(projected, closed + usize::from(closing));
                check_refresh_gates(probe, later, closed, closing);
                let at: Instant = match (self, closed, closing) {
                    (
                        Self::RequireThree | Self::AdvancedFloor | Self::WithdrawExpired,
                        2,
                        false,
                    ) => {
                        // Five real jobs can finish after the third mapping
                        // expires. Project no earlier than their completion.
                        // Only AdvancedFloor moves a floor beyond that reading.
                        let at: Instant = end.max(Instant::now());
                        if self == Self::AdvancedFloor {
                            probe.advance_floor(2, at);
                        }
                        at
                    }
                    (Self::Replacement(_), 1, _) | (Self::LateClose, 2, true) => end,
                    (Self::LateClose, 2, false) => last,
                    (Self::Return, 2, false) => {
                        std::thread::sleep(end.saturating_duration_since(Instant::now()));
                        let now: Instant = Instant::now();
                        assert!(now >= end);
                        now
                    }
                    _ => Instant::now(),
                };
                assert!(at < probe.cutoff);
                if closing {
                    assert!(probe.prepared.replace(false));
                    probe.checked.set(Some(at));
                    closed += 1;
                } else {
                    assert!(!probe.prepared.get());
                    probe.projected.set(Some(at));
                    projected += 1;
                }
                at
            },
            &mut |estimate: Option<&FixtureConditionedCombination>,
                  support: Option<&FixtureOperatorSupport>| {
                assert!(!probe.prepared.replace(true));
                assert!(support.is_none());
                assert_eq!(estimate.is_some(), matches!(staged.len(), 0 | 2));
                if self == Self::WithdrawExpired && staged.len() == 2 {
                    assert_eq!(probe.issuers[2].replace(None), Ok(()));
                }
                staged.push(estimate.copied());
            },
        )?;
        for owner in probe.issuers.iter().chain(later) {
            assert_eq!(Arc::strong_count(owner), 1);
            assert!(!owner.gate_is_held());
        }
        assert!(
            probe
                .observer
                .get()
                .is_some_and(|target: &Arc<super::PowerTarget>| -> bool {
                    target.prepare().is_ok()
                })
        );
        self.verify(
            probe,
            &pair,
            (sent, projected, staged.len(), closed),
            committed.get(),
            &staged,
        )?;
        let abandoned: Option<usize> = (self == Self::AdvancedFloor).then_some(2);
        check_renewal_slots(None, abandoned, probe, &pair)
    }

    /// Verify the exact stopping transition, even when losing the renewed
    /// position would also put the remaining groups below quorum.
    /// # Errors
    /// Reject absent or internally inconsistent member evidence.
    /// # Panics
    /// Refuse smaller replacement batches, hidden re-evaluation or new credit.
    fn verify(
        self,
        probe: &PassProbe<'_>,
        pair: &ManagedProtectedCataloguePairReport,
        progress: (usize, usize, usize, usize),
        committed: usize,
        staged: &[Option<FixtureConditionedCombination>],
    ) -> Result<(), Failure> {
        use crate::ProtectedHistoryError::{Core, MappingWithdrawn};
        use time_core::FixtureConditionedError::{Chronology, Expired, Quorum};

        check_pass_jobs(pair.first(), probe.positions, probe.trial, 3, None, None)?;
        let (expected, refusal): ((usize, usize, usize, usize), Option<ProtectedHistoryError>) =
            match self {
                Self::CrossedReference => {
                    use time_core::{
                        FixtureChartError, FixtureConditionedCombinationError,
                        FixtureReferenceInputError,
                    };
                    assert_eq!(progress, (3, 1, 1, 1));
                    assert_eq!(committed, 0);
                    let failure: ProtectedHistoryError = ProtectedHistoryError::Combination(
                        FixtureConditionedCombinationError::Reference(
                            FixtureReferenceInputError::Projection {
                                source: FixtureChartError::SourceMappingMismatch,
                            },
                        ),
                    );
                    assert_eq!(pair.first().operator_decision(), Some(Err(failure)));
                    assert!(pair.first().operator_members().is_none());
                    assert!(pair.first().combined_estimate().is_none());
                    assert!(pair.second().is_none());
                    return Ok(());
                }
                Self::Return => ((6, 4, 4, 4), None),
                Self::AdvancedFloor => ((5, 3, 2, 2), Some(Core(Chronology))),
                Self::RequireThree => (
                    (5, 3, 2, 2),
                    Some(Core(Quorum(
                        time_core::QuorumError::InsufficientWorkingGroups,
                    ))),
                ),
                Self::WithdrawExpired => ((5, 3, 3, 2), Some(MappingWithdrawn)),
                Self::LateClose => ((5, 3, 3, 3), Some(Core(Expired))),
                Self::Replacement(_) => ((4, 2, 1, 1), Some(Core(Expired))),
            };
        let second: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
        assert_eq!(committed, expected.0 - 3 + usize::from(refusal.is_none()));
        assert_eq!(
            progress,
            expected,
            "{self:?} refusal {:?}",
            second.operator_decision().and_then(Result::err)
        );
        assert_eq!(second.series().len(), expected.0 - 3);
        assert!(second.interruption().is_none() && second.idle_interruption().is_none());
        assert_eq!(second.power_unregistration_error(), None);
        check_collected_series(second, probe.positions, probe.trial, None, None)?;
        check_fresh_jobs(pair.first(), second)?;
        if let Some(reason) = refusal {
            assert_eq!(second.operator_decision(), Some(Err(reason)));
            assert!(second.operator_members().is_none() && second.combined_estimate().is_none());
            assert!(pair.intermediate_decision(expected.0 - 3).is_none());
        }
        if matches!(self, Self::RequireThree | Self::AdvancedFloor) {
            use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups};
            let kind: ProtectedAgreementKind = if self == Self::AdvancedFloor {
                AvailabilityUnknown
            } else {
                InsufficientGroups
            };
            super::assert_quorum(second, Some((3, kind)));
        }
        for (prefix, prepared) in staged
            .iter()
            .take(if refusal.is_some() { expected.0 - 3 } else { 4 })
            .enumerate()
        {
            self.check_decision(pair, prefix, prepared.as_ref())?;
        }
        Ok(())
    }

    /// The principal B earns only the first and third observations.
    /// Re-admission of C must not repeat that learning.
    /// # Errors
    /// Preserve missing decisions, forecasts and arithmetic refusals.
    /// # Panics
    /// Require renewed A and B alone at the gap and the original age on return.
    fn check_decision(
        self,
        pair: &ManagedProtectedCataloguePairReport,
        prefix: usize,
        prepared: Option<&FixtureConditionedCombination>,
    ) -> Result<(), Failure> {
        use time_core::FixturePositionRole::{ExpiredAtProjection, OuterSupporter};
        let gap: bool = prefix == 2;
        let event: ProtectedOperatorObservation = read_refresh(
            pair,
            prefix,
            |index: usize,
             member: &ManagedProtectedSeriesReport,
             role: FixturePositionRole|
             -> Result<(), Failure> {
                assert!(member.evidence().is_some());
                assert_eq!(
                    role,
                    if gap && index == 2 {
                        ExpiredAtProjection
                    } else {
                        OuterSupporter
                    }
                );
                Ok(())
            },
        )?;
        let q: u8 = match self {
            Self::RequireThree | Self::AdvancedFloor | Self::Replacement(3) => 3,
            _ => 2,
        };
        assert_eq!(event.comparison().threshold().configured(), q);
        assert_eq!(
            event.comparison().threshold().working(),
            if gap { 2 } else { 3 }
        );
        assert_eq!(event.comparison().threshold().required(), q);
        let update: &time_core::FixtureReferenceUpdate =
            event.reference_update().ok_or(Failure::Control)?;
        assert_eq!(update.updated_position(), prefix.checked_sub(1));
        assert_eq!(update.principal_position(), Some(1));
        assert_eq!(update.estimate(), prepared);
        assert_eq!(event.emission().is_some(), matches!(prefix, 0 | 2));
        let frequency: &time_core::FixtureConditionedFrequency =
            event.frequency().ok_or(Failure::Control)?;
        let model: time_core::FixtureConditionedForecast =
            frequency.closing_forecast().ok_or(Failure::Control)?;
        assert_eq!(model.emitted_round().get(), if prefix < 2 { 1 } else { 3 });
        assert_eq!(model.principal_position(), 1);
        assert_eq!(model.evaluated_at(), event.closing_coordinate());
        if gap {
            let difference: time_core::FixtureForecastDifference = frequency
                .forecast_difference()
                .ok_or(Failure::Control)?
                .map_err(|_: time_core::FixtureEnclosureError| -> Failure { Failure::Control })?;
            assert_eq!(difference.prior_round(), NonZeroU64::MIN);
            assert_eq!(difference.witness(0), Some(Renewed));
            assert_eq!(difference.witness(1), Some(Renewed));
            assert_eq!(difference.witness(2), None);
        } else {
            assert!(frequency.forecast_difference().is_none());
        }
        if prefix == 3 {
            let previous: time_core::FixtureConditionedForecast = pair
                .intermediate_decision(2)
                .and_then(ProtectedOperatorObservation::frequency)
                .and_then(time_core::FixtureConditionedFrequency::closing_forecast)
                .ok_or(Failure::Control)?;
            assert_eq!(model.received_at(), previous.received_at());
            assert_eq!(model.projected_at(), previous.projected_at());
            assert!(model.evidence_age() >= previous.evidence_age());
        }
        Ok(())
    }
}

/// Only the second earned estimate can consume a forecast here. A
/// carried prediction must not repeat that comparison at a later event.
/// # Errors
/// Refuse a missing operand or an unexpected numerical refusal.
/// # Panics
/// Require the original round, fresh range and both sides of the seed
/// displacement and growth, without printing any local phase values.
fn check_forecast_difference(
    status: &time_core::FixtureConditionedFrequency,
    old: &FixtureConditionedCombination,
    fresh: &FixtureConditionedCombination,
    samples: &[RefreshSample],
    earned_again: bool,
) -> Result<(), Failure> {
    if !earned_again {
        assert!(status.forecast_difference().is_none());
        return Ok(());
    }
    let difference: time_core::FixtureForecastDifference = status
        .forecast_difference()
        .ok_or(Failure::Control)?
        .map_err(|_: time_core::FixtureEnclosureError| -> Failure { Failure::Control })?;
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    // The stratum-two series has just arrived. Its predecessor in
    // catalogue order changed at the earlier, unearned comparison.
    assert_eq!(difference.witness(0), Some(Renewed));
    assert_eq!(difference.witness(1), Some(Renewed));
    match fresh.statuses().len() {
        2 => assert_eq!(difference.witness(2), None),
        3 => {
            assert_eq!(difference.witness(2), Some(Retained));
            assert_eq!(difference.witness(3), None);
        }
        4 => {
            // Sibling and dissenter are still outside the vote.
            assert_eq!(difference.witness(2), None);
            assert_eq!(difference.witness(3), None);
        }
        _ => return Err(Failure::Control),
    }
    let (low, high): (i64, i64) = fresh
        .operator_support()
        .ok_or(Failure::Control)?
        .bounds_q33()
        .ok_or(Failure::Control)?;
    let distance: u64 = old.maximum_displacement_q33().ok_or(Failure::Control)?;
    let (lower, upper): (i128, i128) = difference.bounds_q33();
    // Two or three equal 2^25 skews combine to at least 2^25 / sqrt(3).
    // With Q33 ticks this gives a strict lower bound of 2^57 ticks/s.
    // The elapsed count is u64, so the widened product fits in i128.
    assert!(old.tracking_skew_seconds_per_second() > 16_777_216.0);
    let elapsed: Duration = samples[2]
        .projected
        .checked_duration_since(samples[0].projected)
        .ok_or(Failure::Control)?;
    let ns: u64 = u64::try_from(elapsed.as_nanos())
        .map_err(|_: std::num::TryFromIntError| -> Failure { Failure::Control })?;
    let growth: i128 = (i128::from(ns) << 57) / 1_000_000_000;
    let span: i128 = i128::from(high) - i128::from(low);
    assert!(upper - lower >= span + 2 * (i128::from(distance) + growth));
    Ok(())
}

/// Recompute the rate and prediction using only the two actual earned
/// estimates, the known equal skews and the elapsed projection interval.
/// # Panics
/// Detect lost roundoff, reinitialization or spurious renewal on a read.
pub(super) fn check_frequency_points(
    model: &time_core::FixtureConditionedForecast,
    old: &FixtureConditionedCombination,
    fresh: &FixtureConditionedCombination,
    changed: bool,
    elapsed: f64,
) {
    let prior: f64 = old.phase_rate_seconds_per_second();
    let rate: f64 = fresh.phase_rate_seconds_per_second();
    let skew: f64 = old.tracking_skew_seconds_per_second();
    if !changed {
        assert_eq!(
            model.mean_roundoff_seconds_per_second().to_bits(),
            old.rate_roundoff_seconds_per_second().to_bits()
        );
    }
    assert_eq!(
        skew.to_bits(),
        fresh.tracking_skew_seconds_per_second().to_bits()
    );
    let mean: f64 = if changed {
        prior + 0.75 * (rate - prior)
    } else {
        prior
    };
    let expected_skew: f64 = skew + (rate - prior).abs() * 3.0_f64.sqrt() / 4.0;
    let tolerance: f64 = 16.0 * f64::EPSILON * prior.abs().max(rate.abs()).max(1.0);
    assert!((model.mean_seconds_per_second() - mean).abs() <= tolerance);
    assert!((model.residual_seconds_per_second() - (rate - mean)).abs() <= tolerance);
    assert!(
        (model.skew_seconds_per_second() - expected_skew).abs()
            <= 16.0 * f64::EPSILON * expected_skew
    );
    assert_eq!(
        model.anchor_phase_seconds().to_bits(),
        fresh.phase_seconds().to_bits()
    );
    let phase: f64 = fresh.phase_seconds() + mean * elapsed;
    let growth: f64 = (expected_skew + (rate - mean).abs() + 0.125) * elapsed;
    assert!(
        (model.nominal_phase_seconds() - phase).abs()
            <= tolerance + 8.0 * f64::EPSILON * phase.abs()
    );
    assert!((model.added_growth_seconds() - growth).abs() <= 32.0 * f64::EPSILON * growth);
    assert!(model.added_growth_upper_seconds() >= model.added_growth_seconds());
}

/// Compute the union's outer bounds from direct intersections of the
/// three representatives. Position two is a sibling even after renewal.
/// # Panics
/// A replacement may change both the majority and the support interval.
pub(super) fn check_refresh_geometry(
    bounds: &[(i64, i64); 4],
    decision: &ProtectedOperatorObservation,
    support: FixtureOperatorSupport,
    replaced: usize,
    roles: &[FixturePositionRole],
) {
    use time_core::FixtureOperatorFaultBudget::OneFault;
    use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
    let intersection = |indices: &[usize]| -> Option<(i64, i64)> {
        let mut lower: i64 = i64::MIN;
        let mut upper: i64 = i64::MAX;
        for &index in indices {
            lower = lower.max(bounds[index].0);
            upper = upper.min(bounds[index].1);
        }
        (lower <= upper).then_some((lower, upper))
    };
    let all: Option<(i64, i64)> = intersection(&[0, 1, 3]);
    let one_fault: bool = support.budget() == OneFault;
    let mut hull: Option<(i64, i64)> = all;
    if one_fault {
        for pair in [[0, 1], [0, 3], [1, 3]] {
            if let Some((low, high)) = intersection(&pair) {
                hull = Some(match hull {
                    Some((a, b)) => (a.min(low), b.max(high)),
                    None => (low, high),
                });
            }
        }
    }
    assert_eq!(support.bounds_q33(), hull);
    assert_eq!(support.working(), 3);
    assert_eq!(all.is_some(), matches!(replaced, 2 | 3));
    assert_eq!(
        decision.comparison().maximum_depth(),
        if all.is_some() { 3 } else { 2 }
    );
    assert_eq!(
        decision.comparison().has_common_tick(),
        all.is_some() || one_fault
    );
    assert_eq!(
        decision.agreement_kind(),
        if all.is_some() || one_fault {
            ProtectedAgreementKind::Witnessed
        } else {
            ProtectedAgreementKind::BelowMinimum
        }
    );
    let expected: [FixturePositionRole; 4] = if all.is_some() {
        [OuterSupporter, OuterSupporter, Sibling, OuterSupporter]
    } else if !one_fault {
        [ComparedOnly, ComparedOnly, Sibling, ComparedOnly]
    } else if replaced == 1 {
        [OuterSupporter, ComparedOnly, Sibling, OuterSupporter]
    } else {
        [OuterSupporter, OuterSupporter, Sibling, ComparedOnly]
    };
    assert_eq!(roles, expected);
}

/// Position 1 leads the authenticated pair on stratum. The root distances
/// differ by about one second on a common base over 100 million seconds.
/// One renewal cannot cross a tenfold reselection threshold. Only the
/// leader's own new observation can earn the next estimate in these runs.
/// # Errors
/// Preserve any missing closing observation or unsupported population.
/// # Panics
/// Check both edges of the public report and the actual staged value.
pub(super) fn check_reference_event(
    pair: &ManagedProtectedCataloguePairReport,
    decision: &ProtectedOperatorObservation,
    replaced: usize,
    roles: &[FixturePositionRole],
    staged: Option<FixtureConditionedCombination>,
    trial: RefreshTrial,
) -> Result<(), Failure> {
    use time_core::FixtureCombinationSourceStatus::{Contributor, OutsideWitness, Principal};
    use time_core::FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
    use time_core::FixturePrincipalOutcomeKind::{
        ReferenceReady, RetainedWithoutNewEstimate, Unavailable,
    };
    let update: &time_core::FixtureReferenceUpdate =
        decision.reference_update().ok_or(Failure::Control)?;
    let lost: bool = trial == RefreshTrial::LostWitness && replaced > 0;
    let expected: time_core::FixturePrincipalOutcomeKind = match replaced {
        _ if lost => Unavailable,
        0 | 2 => ReferenceReady,
        _ => RetainedWithoutNewEstimate,
    };
    assert!(decision.principal_requested() && decision.combination_requested());
    assert!(decision.operator_support().is_none());
    assert_eq!(decision.comparison().has_common_tick(), !lost);
    assert_eq!(update.kind(), expected);
    assert_eq!(update.updated_position(), replaced.checked_sub(1));
    assert_eq!(update.principal_position(), (!lost).then_some(1));
    assert_eq!(update.estimate().is_some(), expected == ReferenceReady);
    assert_eq!(update.estimate(), staged.as_ref());
    match roles.len() {
        2 if lost => assert_eq!(roles, [ComparedOnly; 2]),
        2 => assert_eq!(roles, [OuterSupporter; 2]),
        3 => assert_eq!(roles, [OuterSupporter; 3]),
        4 => assert_eq!(
            roles,
            [OuterSupporter, OuterSupporter, Sibling, ComparedOnly]
        ),
        _ => return Err(Failure::Control),
    }
    if let Some(estimate) = update.estimate() {
        assert_eq!(estimate.principal_position(), 1);
        let support: FixtureOperatorSupport =
            estimate.operator_support().ok_or(Failure::Control)?;
        assert_eq!(usize::from(support.working()), roles.len().min(3));
        assert!(support.bounds_q33().is_some() && estimate.maximum_displacement_q33().is_some());
        if roles.len() == 2 {
            assert_eq!(estimate.statuses(), [Contributor, Principal]);
        } else if roles.len() == 3 {
            assert_eq!(estimate.statuses(), [Contributor, Principal, Contributor]);
        } else {
            assert_eq!(
                estimate.statuses(),
                [Contributor, Principal, OutsideWitness, OutsideWitness]
            );
        }
    }
    if replaced == 0 {
        let original: &ManagedProtectedCatalogueReport = pair.first();
        assert!(std::ptr::eq(
            original.initial_principal().ok_or(Failure::Control)?,
            original.series().get(1).ok_or(Failure::Control)?
        ));
        assert_eq!(original.combined_estimate(), update.estimate());
    } else if replaced == roles.len() {
        let current: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
        assert!(current.initial_principal().is_none());
        assert_eq!(current.combined_estimate(), update.estimate());
    }
    Ok(())
}

/// Inspect the actual comparison in the public first, prefix or last report.
/// # Errors
/// Reject a missing or refused observation in a successful prefix.
fn refresh_decision(
    pair: &ManagedProtectedCataloguePairReport,
    replaced: usize,
) -> Result<ProtectedOperatorObservation, Failure> {
    let report: &ManagedProtectedCatalogueReport = if replaced == 0 {
        pair.first()
    } else if replaced == pair.first().population() {
        pair.second().ok_or(Failure::Control)?
    } else {
        return pair
            .intermediate_decision(replaced)
            .copied()
            .ok_or(Failure::Control);
    };
    report
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)
}

/// Follow the model to the original principal at its earning round.
/// # Errors
/// Refuse a missing decision, report or warmup.
/// # Panics
/// A replacement or later evaluation must not relabel a prediction.
fn check_forecast_origin(
    pair: &ManagedProtectedCataloguePairReport,
    decision: &ProtectedOperatorObservation,
    model: &time_core::FixtureConditionedForecast,
    earned: usize,
) -> Result<(), Failure> {
    let series: &ManagedProtectedSeriesReport = if earned == 0 {
        pair.first().series().get(1).ok_or(Failure::Control)?
    } else if earned == pair.first().population() {
        pair.second()
            .ok_or(Failure::Control)?
            .series()
            .get(1)
            .ok_or(Failure::Control)?
    } else {
        pair.intermediate_members(earned)
            .ok_or(Failure::Control)?
            .nth(1)
            .ok_or(Failure::Control)?
            .0
    };
    let facts: &crate::ProtectedSeriesEvidence = series.evidence().ok_or(Failure::Control)?;
    let original: ProtectedOperatorObservation = refresh_decision(pair, earned)?;
    assert_eq!(model.newest_row().context(), facts.context());
    assert_eq!(
        model.newest_row().observation_key(),
        facts.inputs()[2].observation_key()
    );
    assert_coordinate(model.received_at(), facts.inputs()[2].received_at());
    assert_coordinate(model.projected_at(), original.projection_coordinate());
    assert_coordinate(model.evaluated_at(), decision.projection_coordinate());
    Ok(())
}

/// Compare the delivered model with stored rows and the two actual
/// combined rates. Admission is determined independently from stratum,
/// initial credit and the renewed position, including after witness loss.
/// # Errors
/// Preserve an absent report, clock conversion or unsupported prediction.
/// # Panics
/// Check the original source and both times, every rate transition and
/// the absence of model renewal from a mere prediction.
pub(super) fn check_frequency_event(
    pair: &ManagedProtectedCataloguePairReport,
    replaced: usize,
    samples: &[RefreshSample],
    trial: RefreshTrial,
    clock: ExpectedClock,
) -> Result<(), Failure> {
    use time_core::{
        FixtureConditionedForecast, FixtureConditionedFrequency, FixtureFrequencyAdmission,
    };
    let decision: ProtectedOperatorObservation = refresh_decision(pair, replaced)?;
    let Some(current): Option<&RateSample> = samples[replaced].rate.as_ref() else {
        assert!(decision.frequency().is_none());
        return Ok(());
    };
    let changed: bool = replaced >= 2 && trial != RefreshTrial::LostWitness;
    let index: usize = if changed { 2 } else { 0 };
    let event: NonZeroU64 = u64::try_from(replaced + 1)
        .ok()
        .and_then(NonZeroU64::new)
        .ok_or(Failure::Control)?;
    let status: &FixtureConditionedFrequency = decision.frequency().ok_or(Failure::Control)?;
    check_emission(
        &decision,
        event,
        (replaced == index).then_some(current),
        clock,
    )?;
    let expected: FixtureFrequencyAdmission = if replaced == index {
        FixtureFrequencyAdmission::Accepted {
            emitted_round: event,
        }
    } else {
        FixtureFrequencyAdmission::NoReady {
            emitted_round: Some(event),
        }
    };
    assert_eq!(status.admission(), expected);
    let model: &FixtureConditionedForecast = status
        .forecast()
        .map_err(|_: time_core::FixtureFrequencyError| -> Failure { Failure::Control })?;
    let source: &RateSample = samples[index].rate.as_ref().ok_or(Failure::Control)?;
    assert_eq!(model.emitted_round().get(), if changed { 3 } else { 1 });
    assert_eq!(model.principal_position(), 1);
    check_forecast_origin(pair, &decision, model, index)?;
    check_row(model.newest_row(), source);
    assert_eq!(model.projected_at(), source.at);
    assert_eq!(model.received_at(), source.received);
    assert_eq!(model.evaluated_at(), current.at);
    assert_eq!(
        model.evidence_age().nanoseconds(),
        current.at.nanoseconds() - source.received.nanoseconds()
    );
    let old: &FixtureConditionedCombination =
        pair.first().combined_estimate().ok_or(Failure::Control)?;
    let earned: ProtectedOperatorObservation = refresh_decision(pair, index)?;
    let fresh: &FixtureConditionedCombination = earned
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or(Failure::Control)?;
    check_forecast_difference(status, old, fresh, samples, changed && replaced == index)?;
    let elapsed: f64 = decision
        .projected_at()
        .duration_since(earned.projected_at())
        .as_secs_f64();
    check_frequency_points(model, old, fresh, changed, elapsed);
    let closing: Option<FixtureConditionedForecast> = status.closing_forecast();
    assert_eq!(
        closing
            .as_ref()
            .map(FixtureConditionedForecast::evaluated_at),
        Some(decision.closing_coordinate()),
        "missing or mistimed prediction at close {replaced}"
    );
    let point: FixtureConditionedForecast = closing.ok_or(Failure::Control)?;
    assert_eq!(point.received_at(), source.received);
    assert_eq!(point.projected_at(), source.at);
    check_row(point.newest_row(), source);
    assert_eq!(point.emitted_round(), model.emitted_round());
    assert_eq!(point.principal_position(), 1);
    assert_eq!(
        point.evidence_age().nanoseconds(),
        decision.closing_coordinate().nanoseconds() - source.received.nanoseconds()
    );
    let closing_elapsed: f64 = decision
        .checked_at()
        .duration_since(earned.projected_at())
        .as_secs_f64();
    if trial == RefreshTrial::ModelLast && replaced == 2 {
        let prior: &RateSample = samples[0].rate.as_ref().ok_or(Failure::Control)?;
        assert_eq!(
            decision.closing_coordinate().nanoseconds() - prior.received.nanoseconds(),
            MODEL_AGE_NS - 1
        );
        assert!(closing_elapsed > elapsed);
    }
    check_frequency_points(&point, old, fresh, changed, closing_elapsed);
    Ok(())
}
