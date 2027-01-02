// SPDX-License-Identifier: GPL-2.0-only
//! Ordered laboratory acquisitions over the installed catalogue.
//! Each comparison accounts for the latest original at every configured position.

use std::cell::OnceCell;
use std::fmt;
use std::num::NonZeroU32;
use std::sync::{Arc, MutexGuard};
use std::time::Instant;

use time_core::{
    ConfiguredQuorum, FixtureCatalogueReference, FixtureConditionedAgreement,
    FixtureConditionedCombination, FixtureConditionedCombinationError,
    FixtureConditionedCombinationParameters, FixtureConditionedEmission, FixtureConditionedError,
    FixtureConditionedFrequency, FixtureConditionedMembership, FixtureConditionedView,
    FixtureContributor, FixtureOperatorFaultBudget, FixtureOperatorSupport, FixtureOutcomeKind,
    FixturePendingReference, FixturePendingSettledDifference, FixturePositionRole,
    FixturePrincipalError, FixturePrincipalParameters, FixturePrincipalStratum,
    FixtureReferenceInputState, FixtureReferenceUpdate, FixtureRootDistanceLimit,
    FixtureSeriesDeclaration, FixtureSettledDifference, FixtureTerminalFeedback,
    FixtureTerminalReference, QuorumError,
};
use time_domain::{LeapInterpretation, MonotonicDurationNs, MonotonicNs};

use super::{
    Failed, Failure, ManagedPowerObservation, ManagedProtectedReceipt,
    ManagedProtectedSeriesReport, PairPreparation, Preceding, ProtectedPairChart, RunFailed,
    SourceAttempt, SourceConfigurationSnapshot, SourcePolicyAuthority, SourcePolicyError,
    SourceProtectedProbeFailure, job, run_member,
};
#[cfg(any(windows, all(test, target_os = "linux")))]
use crate::cadence::{
    CadenceChange, CadenceRefusal, CadenceRequest, CadenceStatus, CadenceSuccessor,
    ControlledCadence, ControlledCadenceClock,
};
#[cfg(windows)]
use crate::cadence::{CadenceObservation, CadencePolicyIssuer, CadenceUpdate};
use crate::nts_ke_experiment::receiving::history::{HistoryClockClosing, HistoryMappingGuard};
use crate::nts_ke_experiment::receiving::{
    HistoryClock, HistoryMappingLease, ProtectedReceiptAdmission,
};
use crate::nts_ke_experiment::{self as ke, CatalogueBinding, power_target::PowerTarget};
use crate::source_policy::{
    CatalogueOriginals, HistorySelection, PolicyGuard, ProtectedReceiptPolicy,
};
use crate::{ProtectedHistoryComparison, ProtectedHistoryError};

/// Storage bound for the complete population admitted by Core's quorum check.
const MAX_POSITIONS: usize = 16;

/// Reuse the measured anchor selected while matching the locked pass.
/// # Errors
/// Refuse a missing clock without falling back to a historical epoch.
fn catalogue_clock(
    first: &ke::SourceHistory,
) -> Result<(Instant, &Arc<HistoryClock>), ProtectedHistoryError> {
    first
        .reference_clock()
        .ok_or(ProtectedHistoryError::Core(FixtureConditionedError::Chart))
}

/// Recheck the actual observer and every original send under all slot locks.
/// Keep the tuple in this order so power leaves before policy notifications.
/// # Errors
/// Preserve power failure before any policy or individual receipt refusal.
fn catalogue_gates<'a>(
    authority: &'a SourcePolicyAuthority,
    target: &'a PowerTarget,
    members: CatalogueOriginals<'_>,
) -> Result<(impl Drop + 'a, PolicyGuard<'a>), ProtectedHistoryError> {
    let gates: (_, PolicyGuard<'_>) = (
        target
            .lock_after_pass()
            .map_err(|reason: ManagedPowerObservation| match reason {
                ManagedPowerObservation::Invalidated => ProtectedHistoryError::PowerInvalidated,
                ManagedPowerObservation::Unavailable | ManagedPowerObservation::NoEventObserved => {
                    ProtectedHistoryError::PowerUnavailable
                }
            })?,
        authority.catalogue_policy()?,
    );
    for member in members.iter() {
        member
            .check_catalogue_receipts(&gates.1)
            .map_err(ProtectedHistoryError::Policy)?;
    }
    Ok(gates)
}

/// Retain the same evidence for a live shortage and for publication.
/// Fields drop in order on refusal, success and unwind. Power must be
/// released before the policy guard can publish release notifications.
#[must_use = "hold every original through the decision"]
struct LockedCatalogue<'pass, Power, Chart> {
    /// Exclusive for closing, shared for the subsequent status check.
    clock: Chart,
    /// Keep each issuer locked until the decision has been accounted for.
    _held: [Option<HistoryMappingGuard<'pass>>; MAX_POSITIONS],
    /// The original observer's opaque guard.
    _power: Power,
    /// Check and charge only the policy that still owns every receipt.
    policy: PolicyGuard<'pass>,
}

/// Borrow the same issuers for the close and the independent return
/// sample. This bundle never owns a live permit or a second population.
struct CatalogueCustodians<'a> {
    /// Original policy owner.
    authority: &'a SourcePolicyAuthority,
    /// Observer retained across the whole pass.
    target: &'a PowerTarget,
    /// Exact original configurations and operator order.
    members: CatalogueOriginals<'a>,
    /// All original revisions including nonvoters.
    mappings: &'a [Option<CatalogueBinding>],
    /// Measured anchor whose history stays locked through handoff.
    first: &'a ke::SourceHistory,
}

impl<'a> CatalogueCustodians<'a> {
    /// Under the original history locks, check power, policy and every issuer
    /// in catalogue order before taking the chart. Do not wait or allocate.
    /// Earlier locks retire on the first refusal. No reduced population may close.
    /// # Errors
    /// Reject incomplete custody, contention, withdrawal or a changed revision.
    fn hold<Chart>(
        &self,
        acquire: impl FnOnce(&'a HistoryClock) -> Result<Chart, ProtectedHistoryError>,
    ) -> Result<LockedCatalogue<'a, impl Drop + 'a, Chart>, ProtectedHistoryError> {
        let Self {
            authority,
            target,
            members,
            mappings,
            first,
        } = *self;
        let gates: (_, PolicyGuard<'_>) = catalogue_gates(authority, target, members)?;
        let (_, clock): (Instant, &Arc<HistoryClock>) = catalogue_clock(first)?;
        let mut held: [Option<HistoryMappingGuard<'_>>; MAX_POSITIONS] =
            [const { None }; MAX_POSITIONS];
        let slots: &mut [Option<HistoryMappingGuard<'_>>] = held
            .get_mut(..members.len())
            .filter(|slots: &&mut [Option<HistoryMappingGuard<'_>>]| slots.len() == mappings.len())
            .ok_or(ProtectedHistoryError::MappingWithdrawn)?;
        for (slot, binding) in slots.iter_mut().zip(mappings) {
            let retained: &CatalogueBinding = binding
                .as_ref()
                .ok_or(ProtectedHistoryError::MappingWithdrawn)?;
            let original: HistoryMappingGuard<'_> = retained
                .mapping()
                .lock(&gates.1)
                .map_err(|_: ProtectedReceiptAdmission| ProtectedHistoryError::MappingWithdrawn)?;
            if !original.on_clock(clock) {
                return Err(ProtectedHistoryError::MappingWithdrawn);
            }
            *slot = Some(original);
        }
        Ok(LockedCatalogue {
            clock: acquire(clock)?,
            _held: held,
            _power: gates.0,
            policy: gates.1,
        })
    }

    /// Keep the admission gates through accounting. The consumed receipt
    /// stays historical even when the second reader loses its issuer.
    fn observe_correction(
        &self,
        mut custody: LockedCatalogue<'_, impl Drop, HistoryClockClosing<'_>>,
        report: &mut ProtectedOperatorObservation,
        (prior, feedback): (Option<PriorDifference<'_>>, FixtureTerminalFeedback),
        agreement: &FixtureConditionedAgreement<'_, '_>,
        timing: &mut CatalogueTiming,
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) {
        if let Some(committed) =
            report.record_close(&mut custody.clock, prior, feedback, self.members)
            && let Some(floor) = report.observe_delivery(
                self.first,
                agreement,
                committed,
                timing,
                #[cfg(test)]
                inputs,
            )
        {
            drop(custody);
            report.handoff = self.handoff(
                report,
                agreement,
                floor,
                timing,
                #[cfg(test)]
                inputs,
            );
        }
    }

    /// Sample only under original, revalidated authority after the writer
    /// has left. An expired or withdrawn loan can no longer supply status.
    fn handoff(
        &self,
        report: &ProtectedOperatorObservation,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        floor: Instant,
        timing: &mut CatalogueTiming,
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Option<GuardedHandoff> {
        #[cfg(test)]
        inputs.observe(CatalogueRead::Released);
        let held: LockedCatalogue<'_, _, _> = self.hold(HistoryClock::for_handoff).ok()?;
        let sample: GuardedHandoff = report.handoff_reading(
            self.first,
            agreement,
            &held.clock.feedback,
            floor,
            timing,
            #[cfg(test)]
            inputs,
        )?;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if let Some(movement) = held.clock.movement()
            && matches!(
                sample.correction,
                ProtectedCorrectionObservation::Acknowledged {
                    movement_age: Some(_),
                    ..
                }
            )
        {
            // Only this guarded reader records the handoff. No other
            // setter can run while the original catalogue is held.
            movement.handoff.set(sample.sampled).ok()?;
        }
        Some(sample)
    }
}

/// The caller fixes one numerical request before the first acquisition.
#[derive(Clone, Copy)]
pub(in crate::nts_ke_experiment) enum CatalogueChoice {
    /// Evaluate all representatives under the original distance and fault limits.
    Support(FixtureOperatorFaultBudget, FixtureRootDistanceLimit),
    /// Initial scoring only.
    Rank(FixturePrincipalParameters),
    /// Score and combine only within the original population-wide ceiling.
    Combine(
        FixtureConditionedCombinationParameters,
        FixtureRootDistanceLimit,
    ),
}

/// One mutually exclusive calculation on the original ordered series.
#[derive(Clone, Copy, Eq, PartialEq)]
enum OperatorCalculation {
    /// Compare only, without ranking the witness.
    NotRequested,
    /// Conditional offset range, including the possibility of empty support.
    Support(FixtureOperatorSupport),
    /// No guaranteed common tick over the complete winning set.
    NoCommonTick {
        /// Whether the missing tick also withheld a requested combination.
        combination: bool,
    },
    /// Index of the borrowed original chosen by Core.
    Selected(usize),
    /// The checked estimate owns the only index of the selected representative.
    Combined(FixtureConditionedCombination),
    /// Credit-sensitive outcome of one comparison in a single refresh.
    Updated(FixtureReferenceUpdate),
}

/// A single guarded scheduling opportunity for the actual final sender.
/// Private construction and no copy or public report conversion. Consume it
/// before leaving Core's closing decision.
pub(crate) struct SupportedPoll<'pass> {
    /// Original reservation and immutable identity.
    policy: &'pass ProtectedReceiptPolicy,
    /// Original application send bracket, independent of policy bookkeeping.
    sent: Instant,
    /// The common closing sample in the local scheduler's domain.
    checked: Instant,
    /// Same history used to convert the closing sample to Core time.
    first: &'pass ke::SourceHistory,
    /// Strict poll limit from every input in the guarded comparison.
    input_cutoff: MonotonicNs,
    /// Inclusive endpoint of the original admitted reference chart.
    chart_end: MonotonicNs,
    /// Exactly the newly learned model whose comparison earned this poll.
    model: &'pass FixtureConditionedFrequency,
    /// Same final views and distance limit as the guarded close.
    agreement: &'pass FixtureConditionedAgreement<'pass, 'pass>,
}

impl<'pass> SupportedPoll<'pass> {
    /// A signed support-minus-forecast interval in Q33 ticks must contain
    /// zero. Contact alone never earns a scheduling change.
    const fn overlaps((low, high): (i128, i128)) -> bool {
        low <= 0 && high >= 0
    }

    /// Only a fully renewed, consistent comparison may defer one operation.
    /// A failed bound, expired predecessor or missing original keeps the
    /// current schedule. Never extrapolate beyond the input horizon.
    fn after_renewal(
        through: MonotonicNs,
        prior: u64,
        current: &'pass ProtectedOperatorObservation,
        lenders: &CatalogueCustodians<'pass>,
        agreement: &'pass FixtureConditionedAgreement<'pass, 'pass>,
    ) -> Option<(Self, u64)> {
        let members: CatalogueOriginals<'pass> = lenders.members;
        let last: usize = members.len().checked_sub(1)?;
        let round: u64 = prior.checked_add(u64::try_from(members.len()).ok()?)?;
        let model: &FixtureConditionedFrequency = current.learned(last, Some(last), round)?;
        let difference: time_core::FixtureForecastDifference = model.forecast_difference()?.ok()?;
        if current.closing > through
            || difference.prior_round().get() != prior
            || !Self::overlaps(difference.bounds_q33())
            || !(0..members.len()).all(|position: usize| -> bool {
                difference.witness(position) == Some(time_core::FixtureForecastWitness::Renewed)
            })
        {
            return None;
        }
        let original: &ManagedProtectedReceipt = members.iter().last()?.committed_terminal()?.0;
        Some((
            Self {
                policy: original.history.receipt_policy()?,
                sent: original.application_clock_captures()[0].monotonic_after(),
                checked: current.checked,
                first: lenders.first,
                input_cutoff: current.input_cutoff,
                chart_end: current.emission()?.domain().end(),
                model,
                agreement,
            },
            round,
        ))
    }

    /// Borrow only the original debit under the enclosing policy guard.
    pub(crate) const fn stamp(&self) -> &'pass ProtectedReceiptPolicy {
        self.policy
    }

    /// The actual capped floor must strictly precede every input cutoff
    /// and remain on the chart and inside the new forecast's own limits.
    /// Recheck every original projection horizon and aged distance there,
    /// without changing membership or advancing the measured comparison.
    /// Losing this optional delay preserves the original paid schedule.
    pub(crate) fn permits(self, sent: Instant, due: Instant) -> bool {
        self.sent == sent
            && sent <= self.checked
            && self.checked < due
            && self
                .first
                .comparison_time(due)
                .is_ok_and(|at: MonotonicNs| -> bool {
                    at < self.input_cutoff
                        && at <= self.chart_end
                        && self.model.check_forecast_at(at).is_ok()
                        && self.agreement.check_closing_time(at).is_ok()
                })
    }
}

/// Keep measurement state and its unbroken support lineage on this chart.
/// No historical report or deferred send can recreate a lost opportunity.
struct ReferenceSequence<'chart> {
    /// Moved into each guarded comparison, restored on a successful close.
    current: Option<FixtureCatalogueReference<'chart>>,
    /// Expected prior emission for scheduling. Lost on the first failed
    /// comparison even if a later measurement repairs the oscillator.
    poll_prior: Option<u64>,
}

/// The pass plan selects the effect before any replacement. Only the
/// ordinary terminal path can offer the scoped correction loan.
#[derive(Clone, Copy, Eq, PartialEq)]
enum RenewalEnd {
    /// End the ordinary single renewal.
    Terminal,
    /// Give up the loan for one more ordered pass on this reference.
    Continue,
    /// Complete that extra pass without another handoff or a loan.
    Measurement,
}

/// Borrow the only score owner, with the position taken from the actual
/// acquisition. Absence of a previous report identifies the initial pass.
struct ReferenceStep<'pass, 'chart> {
    /// Earlier state is consumed by preparation. A refusal ends the sequence.
    sequence: &'pass mut ReferenceSequence<'chart>,
    /// Chosen once for this entire renewal, independent of its result.
    end: RenewalEnd,
    /// Retain the first allocation independently of any position's replacement.
    original: &'chart OnceCell<(Instant, Arc<HistoryClock>)>,
    /// Actual new position, absent on the first complete comparison.
    replacement: Option<usize>,
    /// Last uninterrupted horizon, only at a complete renewal.
    supported_through: Option<MonotonicNs>,
}

impl<'chart> ReferenceStep<'_, 'chart> {
    /// Bind the exact origin and allocation already checked across every slot
    /// by the history owner. The first position may be a declared absence.
    /// # Errors
    /// Reject an absent chart or any substitution between ordered decisions.
    fn charts<'step>(
        &self,
        first: &'step ke::SourceHistory,
    ) -> Result<
        (
            &'chart time_core::FixtureAffineChart,
            &'step time_core::FixtureAffineChart,
        ),
        ProtectedHistoryError,
    > {
        let (origin, source): (Instant, &Arc<HistoryClock>) = catalogue_clock(first)?;
        let original: &'chart (Instant, Arc<HistoryClock>) = self
            .original
            .get_or_init(|| -> (Instant, Arc<HistoryClock>) { (origin, Arc::clone(source)) });
        if origin != original.0 || !Arc::ptr_eq(source, &original.1) {
            return Err(ProtectedHistoryError::Core(FixtureConditionedError::Chart));
        }
        Ok((&original.1.reference, &source.reference))
    }

    /// Keep only a completely checked closing comparison for the next
    /// renewal. Scheduling may already be more restrictive than the proposal.
    /// Record that continuity independently of any actual change to the floor.
    fn schedule(
        &mut self,
        report: &ProtectedOperatorObservation,
        lenders: &CatalogueCustodians<'_>,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        policy: &mut PolicyGuard<'_>,
    ) {
        if let Some(prior) = self.sequence.poll_prior.take()
            && let Some(through) = self.supported_through
            && let Some((poll, round)) =
                SupportedPoll::after_renewal(through, prior, report, lenders, agreement)
        {
            self.sequence.poll_prior = Some(round);
            policy.defer_supported_poll(poll);
        }
    }

    /// Close the complete decision under the original power, policy and
    /// mapping guards. Retain the producer through each prefix and only
    /// across the explicit measurement handoff at the end of a full renewal.
    /// No callback or controller input is public.
    /// # Errors
    /// Preserve the original measured refusal before checking cutoffs that
    /// include even absent positions. Reject a missing or misplaced update.
    fn close(
        step: Option<Self>,
        staged: Option<FixturePendingReference<'_, 'chart>>,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        report: &mut ProtectedOperatorObservation,
        lenders: &CatalogueCustodians<'_>,
        policy: &mut PolicyGuard<'_>,
        #[cfg(test)] observer: (Option<&ReferenceObserver<'_>>, &mut HistoryClockClosing<'_>),
    ) -> Result<FixtureTerminalFeedback, ProtectedHistoryError> {
        let closing: MonotonicNs = report.closing;
        // Pending references close their own borrowed agreement. Ordinary
        // comparisons and expired inputs still require that same check.
        if step.is_none() || closing > report.input_cutoff {
            agreement
                .check_closing_time(closing)
                .map_err(ProtectedHistoryError::Core)?;
            if closing > report.input_cutoff {
                return Err(ProtectedHistoryError::Core(
                    FixtureConditionedError::Expired,
                ));
            }
        }
        let (mut progress, pending): (Self, FixturePendingReference<'_, 'chart>) =
            match (step, staged) {
                (None, None) => return Ok(FixtureTerminalFeedback::Unissued),
                (Some(progress), Some(pending)) => (progress, pending),
                _ => {
                    return Err(ProtectedHistoryError::Principal(
                        FixturePrincipalError::Invariant,
                    ));
                }
            };
        let refusal = |error: FixtureConditionedCombinationError| -> ProtectedHistoryError {
            match error {
                FixtureConditionedCombinationError::Closing(cause) => {
                    ProtectedHistoryError::Core(cause)
                }
                other => ProtectedHistoryError::Combination(other),
            }
        };
        // Check the outgoing view before either closing path consumes it.
        // A gap costs only the optional delay, even if later learning succeeds.
        if progress.replacement.is_some()
            && progress.sequence.poll_prior.is_some()
            && !pending.replaced_projection_covers(closing)
        {
            progress.sequence.poll_prior = None;
        }
        // Count configured positions, including nonvoters. Core independently
        // confirms the last replacement against its immutable original roster.
        let complete: bool = progress.replacement.is_some_and(|index: usize| -> bool {
            index.checked_add(1) == Some(report.population)
        });
        if complete && progress.end == RenewalEnd::Terminal {
            let mut publish = |terminal: &FixtureTerminalReference<'_, 'chart>,
                               report: &mut ProtectedOperatorObservation|
             -> () {
                report.frequency = terminal.frequency().copied();
                report.emission = terminal.emission().copied();
                progress.schedule(report, lenders, agreement, policy);
            };
            #[cfg(test)]
            {
                let (inspect, clock) = observer;
                return clock
                    .finish_trial(
                        pending,
                        closing,
                        lenders.members,
                        inspect,
                        report,
                        &mut publish,
                    )
                    .map_err(refusal);
            }
            #[cfg(not(test))]
            return pending
                .finish(
                    closing,
                    |terminal: FixtureTerminalReference<'_, 'chart>| -> () {
                        publish(&terminal, report);
                    },
                )
                .map(|((), feedback): ((), FixtureTerminalFeedback)| feedback)
                .map_err(refusal);
        }
        let next: FixtureCatalogueReference<'chart> =
            if complete && progress.end == RenewalEnd::Continue {
                pending.close_for_renewal(closing)
            } else {
                pending.close(closing)
            }
            .map_err(refusal)?;
        report.frequency = next.frequency().copied();
        report.emission = next.emission().copied();
        if complete {
            progress.schedule(report, lenders, agreement, policy);
        }
        progress.sequence.current = Some(next);
        #[cfg(test)]
        if let (Some(inspect), clock) = observer
            && clock.unused()
        {
            inspect(report, None);
        }
        Ok(FixtureTerminalFeedback::Unissued)
    }
}

impl OperatorCalculation {
    /// Standalone support is distinct from evidence held by a new estimate.
    const fn support(&self) -> Option<&FixtureOperatorSupport> {
        match self {
            Self::Support(value) => Some(value),
            _ => None,
        }
    }

    /// Borrow only a newly computed estimate, including on a renewal.
    fn estimate(&self) -> Option<&FixtureConditionedCombination> {
        match self {
            Self::Combined(estimate) => Some(estimate),
            Self::Updated(update) => update.estimate(),
            Self::NotRequested
            | Self::Selected(_)
            | Self::NoCommonTick { .. }
            | Self::Support(_) => None,
        }
    }

    /// Bind the terminal stratum to the exact history view at this position.
    /// # Errors
    /// Refuse missing original receipts or an unusable authenticated stratum.
    fn stratum(
        member: &ManagedProtectedSeriesReport,
        view: &FixtureConditionedView<'_>,
    ) -> Result<FixturePrincipalStratum, ProtectedHistoryError> {
        let [_, _, terminal]: [&ManagedProtectedReceipt; 3] = member
            .completed_series()
            .ok_or(ProtectedHistoryError::Policy(SourcePolicyError::Stale))?;
        FixturePrincipalStratum::new(view.interval().label(), terminal.peer_stratum())
            .map_err(ProtectedHistoryError::Principal)
    }

    /// Visit the already matched live series without renumbering them.
    /// The caller checks the original width and projected count.
    fn projected_members<'pass>(
        members: CatalogueOriginals<'pass>,
        roles: &'pass [FixturePositionRole],
    ) -> impl Iterator<Item = (usize, &'pass ManagedProtectedSeriesReport)> {
        members.iter().enumerate().filter(
            |(index, _): &(usize, &ManagedProtectedSeriesReport)| -> bool {
                roles
                    .get(*index)
                    .is_some_and(|role: &FixturePositionRole| -> bool {
                        !matches!(
                            role,
                            FixturePositionRole::ExpiredAtProjection
                                | FixturePositionRole::Unmeasured
                        )
                    })
            },
        )
    }

    /// Supply declarations only for original checked gaps. The measured
    /// series, including dissenters, enter Core through the agreement.
    /// # Errors
    /// Refuse a missing binding or a gap without an original declaration.
    fn seed_declarations(
        members: CatalogueOriginals<'_>,
        mappings: &[Option<CatalogueBinding>],
        roles: &[FixturePositionRole],
        horizon: MonotonicDurationNs,
    ) -> Result<[Option<FixtureSeriesDeclaration>; MAX_POSITIONS], ProtectedHistoryError> {
        let stale: ProtectedHistoryError = ProtectedHistoryError::Policy(SourcePolicyError::Stale);
        let mut gaps: [Option<FixtureSeriesDeclaration>; MAX_POSITIONS] = [None; MAX_POSITIONS];
        if mappings.len() != members.len()
            || roles.len() != members.len()
            || roles.len() > gaps.len()
        {
            return Err(stale);
        }
        for (index, ((member, binding), role)) in
            members.iter().zip(mappings).zip(roles).enumerate()
        {
            let original: &CatalogueBinding = binding.as_ref().ok_or(stale)?;
            match role {
                FixturePositionRole::Unmeasured => {
                    let operator: time_core::DeclaredOperator =
                        member.configuration().declared_operator().ok_or(stale)?;
                    gaps[index] = Some(
                        original
                            .absence_declaration(operator, horizon)
                            .ok_or(stale)?,
                    );
                }
                FixturePositionRole::ExpiredAtProjection => return Err(stale),
                FixturePositionRole::Sibling
                | FixturePositionRole::ComparedOnly
                | FixturePositionRole::OuterSupporter => {
                    if original.absence_through().is_some() {
                        return Err(stale);
                    }
                }
            }
        }
        Ok(gaps)
    }

    /// Bind the terminal strata to the live views in catalogue order.
    /// Width and live membership are checked before this step.
    /// # Errors
    /// Reject an empty projection, lost receipt or invalid stratum.
    fn projected_strata(
        members: CatalogueOriginals<'_>,
        roles: &[FixturePositionRole],
        views: &[FixtureConditionedView<'_>],
    ) -> Result<[FixturePrincipalStratum; MAX_POSITIONS], ProtectedHistoryError> {
        let invalid: ProtectedHistoryError =
            ProtectedHistoryError::Principal(FixturePrincipalError::Invariant);
        let mut originals = Self::projected_members(members, roles);
        let (_, first): (usize, &ManagedProtectedSeriesReport) = originals.next().ok_or(invalid)?;
        let (view, others): (&FixtureConditionedView<'_>, &[FixtureConditionedView<'_>]) =
            views.split_first().ok_or(invalid)?;
        let mut strata: [FixturePrincipalStratum; MAX_POSITIONS] =
            [Self::stratum(first, view)?; MAX_POSITIONS];
        let remaining: &mut [FixturePrincipalStratum] =
            strata.get_mut(1..views.len()).ok_or(invalid)?;
        for (slot, ((_, member), original)) in remaining.iter_mut().zip(originals.zip(others)) {
            *slot = Self::stratum(member, original)?;
        }
        Ok(strata)
    }

    /// Read the conflicting job's original declaration and first send.
    /// The locked catalogue already matched the complete triplet, slot,
    /// operator and shared chart. Never use the older fit still in storage.
    /// # Errors
    /// Refuse an unbound position, a missing stamp or a foreign origin.
    fn withheld_replacement(
        index: usize,
        members: CatalogueOriginals<'_>,
        mappings: &[Option<CatalogueBinding>],
        first: &ke::SourceHistory,
        horizon: MonotonicDurationNs,
    ) -> Result<(FixtureSeriesDeclaration, MonotonicNs), ProtectedHistoryError> {
        let stale: ProtectedHistoryError = ProtectedHistoryError::Policy(SourcePolicyError::Stale);
        let binding: &CatalogueBinding =
            mappings.get(index).and_then(Option::as_ref).ok_or(stale)?;
        let sent: Instant = binding.conflict_send().ok_or(stale)?;
        let operator: time_core::DeclaredOperator = members
            .iter()
            .nth(index)
            .ok_or(stale)?
            .configuration()
            .declared_operator()
            .ok_or(stale)?;
        let gap: FixtureSeriesDeclaration = binding
            .absence_declaration(operator, horizon)
            .ok_or(stale)?;
        Ok((
            gap,
            first
                .comparison_time(sent)
                .map_err(ProtectedHistoryError::Core)?,
        ))
    }

    /// Evaluate the chosen request on the original locked views once.
    /// Keep every projected position aligned, including nonvoters. Core
    /// checks each live subset against that roster and its retained cutoffs.
    /// # Errors
    /// Refuse mismatched inputs, unsupported arithmetic or lost original identity.
    fn choose<'step, 'chart>(
        request: &CatalogueComparison,
        members: CatalogueOriginals<'_>,
        mappings: &[Option<CatalogueBinding>],
        (agreement, first): (
            &'step FixtureConditionedAgreement<'step, 'step>,
            &'step ke::SourceHistory,
        ),
        roles: &[FixturePositionRole],
        step: Option<&mut ReferenceStep<'_, 'chart>>,
        staged: &mut Option<FixturePendingReference<'step, 'chart>>,
    ) -> Result<Self, ProtectedHistoryError> {
        let Some(choice): Option<CatalogueChoice> = request.choice else {
            return Ok(Self::NotRequested);
        };
        let views: &[FixtureConditionedView<'_>] = agreement.views();
        let invalid: ProtectedHistoryError =
            ProtectedHistoryError::Principal(FixturePrincipalError::Invariant);
        if roles.len() != members.len() {
            return Err(invalid);
        }
        if Self::projected_members(members, roles).count() != views.len() {
            return Err(invalid);
        }
        // Support uses the full working population without ranking it.
        let parameters: FixturePrincipalParameters = match choice {
            CatalogueChoice::Support(budget, _) => {
                return agreement
                    .operator_support(budget)
                    .map(Self::Support)
                    .map_err(ProtectedHistoryError::Core);
            }
            CatalogueChoice::Rank(parameters) => parameters,
            CatalogueChoice::Combine(settings, _) => {
                let declarations: [FixturePrincipalStratum; MAX_POSITIONS] =
                    Self::projected_strata(members, roles, views)?;
                let original: &[FixturePrincipalStratum] =
                    declarations.get(..views.len()).ok_or(invalid)?;
                let result: Self = if let Some(refresh) = step {
                    let (bound, source): (
                        &time_core::FixtureAffineChart,
                        &time_core::FixtureAffineChart,
                    ) = refresh.charts(first)?;
                    let next: FixturePendingReference<'step, 'chart> =
                        match (refresh.sequence.current.take(), refresh.replacement) {
                            (None, None) => {
                                let gaps: [Option<FixtureSeriesDeclaration>; MAX_POSITIONS] =
                                    Self::seed_declarations(
                                        members,
                                        mappings,
                                        roles,
                                        request.horizon,
                                    )?;
                                FixtureReferenceInputState::new(bound).prepare_catalogue(
                                    source,
                                    agreement,
                                    settings,
                                    original,
                                    gaps.get(..members.len()).ok_or(invalid)?,
                                )
                            }
                            (Some(previous), Some(index))
                                if roles.get(index) == Some(&FixturePositionRole::Unmeasured) =>
                            {
                                let (gap, sent): (FixtureSeriesDeclaration, MonotonicNs) =
                                    Self::withheld_replacement(
                                        index,
                                        members,
                                        mappings,
                                        first,
                                        request.horizon,
                                    )?;
                                previous.advance_unmeasured(source, agreement, original, gap, sent)
                            }
                            (Some(previous), Some(_)) => {
                                previous.advance(source, agreement, original)
                            }
                            _ => return Err(invalid),
                        }
                        .map_err(ProtectedHistoryError::Combination)?;
                    let observation: FixtureReferenceUpdate = next.observation();
                    if observation.updated_position() != refresh.replacement
                        || observation
                            .principal_position()
                            .is_some_and(|index: usize| index >= members.len())
                    {
                        return Err(invalid);
                    }
                    *staged = Some(next);
                    Self::Updated(observation)
                } else {
                    agreement
                        .initial_catalogue_combination(settings, original, roles)
                        .map_err(ProtectedHistoryError::Combination)?
                        .map_or(Self::NoCommonTick { combination: true }, Self::Combined)
                };
                if result
                    .estimate()
                    .is_some_and(|estimate: &FixtureConditionedCombination| {
                        estimate.statuses().len() != members.len()
                            || estimate.principal_position() >= members.len()
                    })
                {
                    return Err(invalid);
                }
                return Ok(result);
            }
        };
        Self::rank_initial(agreement, parameters, members, roles)
    }

    /// Translate the first principal's exact live view back to its original
    /// position. A checked absence never owns a view or receives a rank.
    /// # Errors
    /// Preserve the original ranking failure or missing catalogue identity.
    fn rank_initial(
        agreement: &FixtureConditionedAgreement<'_, '_>,
        parameters: FixturePrincipalParameters,
        members: CatalogueOriginals<'_>,
        roles: &[FixturePositionRole],
    ) -> Result<Self, ProtectedHistoryError> {
        let invalid: ProtectedHistoryError =
            ProtectedHistoryError::Principal(FixturePrincipalError::Invariant);
        let views: &[FixtureConditionedView<'_>] = agreement.views();
        let Some(chosen): Option<&FixtureConditionedView<'_>> = agreement
            .initial_principal(
                parameters,
                Self::projected_strata(members, roles, views)?
                    .get(..views.len())
                    .ok_or(invalid)?,
            )
            .map_err(ProtectedHistoryError::Principal)?
        else {
            return Ok(Self::NoCommonTick { combination: false });
        };
        for ((index, _), original) in Self::projected_members(members, roles).zip(views) {
            if std::ptr::eq(original, chosen) {
                return Ok(Self::Selected(index));
            }
        }
        Err(invalid)
    }
}

/// Why the requested pass did or did not establish a common tick. This
/// describes the original declared groups only. It establishes neither
/// live availability nor authority to adjust a clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "inspect the original agreement or the reason it was unavailable"]
pub enum ProtectedAgreementKind {
    /// The pass failed without a usable comparison. Inspect the original error.
    AvailabilityUnknown,
    /// The population could not meet the request or the two-group floor.
    InsufficientGroups,
    /// At most half of the working groups intersected.
    NoMajority,
    /// A strict majority intersected but fell short of the requested minimum.
    BelowMinimum,
    /// More than one disconnected interval attained the same maximum depth.
    Ambiguous,
    /// The outer witness did not guarantee a common inward-rounded Q33 tick.
    NoCommonTick,
    /// One maximum component with a guaranteed common tick at evaluation.
    Witnessed,
}

impl ProtectedAgreementKind {
    /// Read only Core's sealed geometry. Positional comparisons never
    /// establish agreement between declared operators.
    pub(in crate::nts_ke_experiment) const fn from_comparison(
        comparison: &ProtectedHistoryComparison,
    ) -> Self {
        if !comparison.by_declared_operator() {
            return Self::AvailabilityUnknown;
        }
        match comparison.outer() {
            FixtureOutcomeKind::Empty | FixtureOutcomeKind::InsufficientPopulation => {
                Self::InsufficientGroups
            }
            FixtureOutcomeKind::NoMajority => Self::NoMajority,
            FixtureOutcomeKind::InsufficientAgreement => Self::BelowMinimum,
            FixtureOutcomeKind::UnsupportedAmbiguousFixture => Self::Ambiguous,
            FixtureOutcomeKind::WitnessedFixture if comparison.has_common_tick() => Self::Witnessed,
            FixtureOutcomeKind::WitnessedFixture => Self::NoCommonTick,
        }
    }
}

/// Historical effect at one guarded catalogue read. This reports only the
/// operation of the same terminal close. It grants neither clock permission
/// nor a fresh estimate. An unresolved operation has no inferred displacement.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "distinguish outstanding delivery from an admitted terminal record"]
pub enum ProtectedCorrectionObservation {
    /// A request was spent without a matching acknowledgement.
    Outstanding,
    /// A matching receipt was admitted. An unknown receipt differs from both
    /// absence and an explicit proof of no effect. Never retry based on this.
    Acknowledged {
        /// Operation local to this exact catalogue sequence.
        ordinal: std::num::NonZeroU64,
        /// Time from acknowledgement to the publication sample.
        receipt_age: MonotonicDurationNs,
        /// Time from the effective interval end, including reporting delay.
        /// Absent for unknown delivery and proof of no effect.
        movement_age: Option<MonotonicDurationNs>,
        /// Historical total movement, independent of the forecast or requested rate.
        receipt: time_core::FixtureRateReceipt,
    },
}

impl fmt::Debug for ProtectedCorrectionObservation {
    /// Hide displacement, timing and internal labels.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ProtectedCorrectionObservation { .. }")
    }
}

/// One accepted read under reacquired custody. The host instant sets the
/// successor floor. Only the original chart coordinate ages Core receipts.
#[derive(Clone, Copy, Eq, PartialEq)]
struct GuardedHandoff {
    /// Actual host sample after the accounting read.
    sampled: Instant,
    /// Same sample on the original, still covered chart.
    at: MonotonicNs,
    /// Readback of the original operation at this coordinate.
    correction: ProtectedCorrectionObservation,
}

/// One declared-operator comparison sealed before retiring the pass observer.
/// These readings are historical. This grants no live authority, independent
/// clock reference, provider independence or permission to correct.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "inspect the comparison and its original evaluation and closing instants"]
pub struct ProtectedOperatorObservation {
    /// Instant supplied to all projections before any comparison.
    projected: Instant,
    /// Final observation under the pass gates, after the numerical work.
    checked: Instant,
    /// Actual common projection coordinate of the contributing fits.
    projection: MonotonicNs,
    /// The coordinate checked under the original guards before publication.
    closing: MonotonicNs,
    /// First inclusive input cutoff across all projected positions, including nonvoters.
    input_cutoff: MonotonicNs,
    /// Oldest last receipt among the declared supporters, aged once at close.
    oldest_supporter_age: Option<MonotonicDurationNs>,
    /// Geometry of the original projection, including complete disagreement.
    comparison: ProtectedHistoryComparison,
    /// Original catalogue order, including positions already expired at projection.
    roles: [FixturePositionRole; MAX_POSITIONS],
    /// Only the original checked population may be paired with these roles.
    population: usize,
    /// Historical calculation over the exact original series.
    calculation: OperatorCalculation,
    /// First committed comparison with the previous chart, separate from
    /// any oscillator learned or retained on this chart.
    settled: Option<Result<FixtureSettledDifference, FixtureConditionedCombinationError>>,
    /// Private return channel from the current loan until reconciliation.
    pub(in crate::nts_ke_experiment) delivery:
        Result<Option<time_core::FixtureRateReceipt>, time_core::FixturePhaseRetirementReason>,
    /// A missing publish sample never erases the consumed operation.
    correction: Option<ProtectedCorrectionObservation>,
    /// Keep the actual handoff reading as the next preparation floor.
    handoff: Option<GuardedHandoff>,
    /// Optional, conditional oscillator history checked at this same close.
    frequency: Option<FixtureConditionedFrequency>,
    /// The newly admitted reference, independent of oscillator learning.
    emission: Option<FixtureConditionedEmission>,
}

/// A speculative comparison can fail without invalidating fresh support.
type PriorDifference<'a> =
    Result<FixturePendingSettledDifference<'a>, FixtureConditionedCombinationError>;

/// Freeze against the actual population before ranking or learning. All
/// history slots remain locked through the live check of this same clock.
fn prior_difference<'a>(
    clock: &'a HistoryClock,
    agreement: &'a FixtureConditionedAgreement<'a, 'a>,
) -> Option<PriorDifference<'a>> {
    Some(match clock.prior_prediction()? {
        Ok(value) => value.prepare_difference(agreement),
        Err(reason) => Err(FixtureConditionedCombinationError::Frequency(*reason)),
    })
}

impl ProtectedOperatorObservation {
    /// Seal the original geometry and times together under the catalogue
    /// guards. The caller attaches reference effects only after this succeeds.
    /// # Errors
    /// Preserve the original evidence or chronology refusal before settlement.
    fn at_close(
        (agreement, calendar): (&FixtureConditionedAgreement<'_, '_>, &LeapInterpretation),
        (projected, projection): (Instant, MonotonicNs),
        (checked, closing): (Instant, MonotonicNs),
        input_cutoff: MonotonicNs,
        roles: [FixturePositionRole; MAX_POSITIONS],
        population: usize,
        calculation: OperatorCalculation,
    ) -> Result<Self, ProtectedHistoryError> {
        let (comparison, oldest_supporter_age): (
            ProtectedHistoryComparison,
            Option<MonotonicDurationNs>,
        ) = Self::compare_at_close(agreement, calendar, closing)?;
        Ok(Self {
            projected,
            checked,
            projection,
            closing,
            input_cutoff,
            oldest_supporter_age,
            comparison,
            roles,
            population,
            calculation,
            settled: None,
            delivery: Ok(None),
            correction: None,
            handoff: None,
            frequency: None,
            emission: None,
        })
    }

    /// Keep the geometry and receipt times tied to a single Core agreement.
    /// Each supporter contributes its latest receive in the original time domain.
    /// # Errors
    /// Refuse missing evidence or reversed time before closing the reference.
    pub(in crate::nts_ke_experiment) fn compare_at_close(
        agreement: &FixtureConditionedAgreement<'_, '_>,
        calendar: &LeapInterpretation,
        closing: MonotonicNs,
    ) -> Result<(ProtectedHistoryComparison, Option<MonotonicDurationNs>), ProtectedHistoryError>
    {
        let comparison: ProtectedHistoryComparison =
            ProtectedHistoryComparison::from_agreement(agreement, calendar);
        if ProtectedAgreementKind::from_comparison(&comparison) != ProtectedAgreementKind::Witnessed
        {
            return Ok((comparison, None));
        }
        let invalid: ProtectedHistoryError =
            ProtectedHistoryError::Core(FixtureConditionedError::Invariant);
        let mut oldest: Option<MonotonicNs> = None;
        // Core's compact roles correspond to the projected views. The full
        // catalogue also contains gaps and already expired positions.
        for (view, role) in agreement.views().iter().zip(agreement.membership().roles()) {
            if *role == FixturePositionRole::OuterSupporter {
                let received: MonotonicNs =
                    view.contributors().last().ok_or(invalid)?.received_at();
                oldest = Some(oldest.map_or(received, |prior: MonotonicNs| prior.min(received)));
            }
        }
        let age: MonotonicDurationNs = closing.duration_since(oldest.ok_or(invalid)?).map_err(
            |_: time_domain::DomainError| {
                ProtectedHistoryError::Core(FixtureConditionedError::Chronology)
            },
        )?;
        Ok((comparison, Some(age)))
    }

    /// Inspect the operation observed on this close only. Absence includes
    /// no issue and refused publication, never proof of no movement. Ages
    /// were frozen under the original gates and do not certify current time.
    #[must_use]
    pub const fn correction(&self) -> Option<ProtectedCorrectionObservation> {
        self.correction
    }

    /// Inspect the same operation sampled again before leaving the locked
    /// histories. Ages are relative to this later observation, not to the
    /// first read. Absence includes loss of authority between observations.
    /// Neither snapshot grants permission to issue or retry a correction.
    #[must_use]
    pub const fn correction_at_handoff(&self) -> Option<ProtectedCorrectionObservation> {
        match self.handoff {
            Some(reading) => Some(reading.correction),
            None => None,
        }
    }

    /// Finish readback after recording the actual effect. The caller keeps
    /// all catalogue locks until this historical projection is immutable.
    /// Withhold it on time regression, stale evidence, a retired controller
    /// or unavailable live authority. No refusal rolls back the receipt.
    fn observe_delivery(
        &mut self,
        first: &ke::SourceHistory,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        feedback: &FixtureTerminalFeedback,
        timing: &mut CatalogueTiming,
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Option<Instant> {
        let delivery: Option<time_core::FixtureRateReceipt> =
            std::mem::replace(&mut self.delivery, Ok(None)).ok()?;
        let sampled: Instant = timing
            .sample(
                #[cfg(test)]
                (inputs, CatalogueRead::Accounting),
            )
            .ok()?;
        let at: MonotonicNs = self.delivery_time(first, agreement, sampled)?;
        self.correction = self.accounting(feedback, delivery, at);
        self.correction
            .map(|_: ProtectedCorrectionObservation| sampled)
    }

    /// Use the original projection bounds even when the input leases last
    /// longer. A report cannot recreate the agreement or supply a timestamp.
    fn delivery_time(
        &self,
        first: &ke::SourceHistory,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        sampled: Instant,
    ) -> Option<MonotonicNs> {
        let at: MonotonicNs = first.comparison_time(sampled).ok()?;
        if sampled < self.checked || at > self.input_cutoff {
            return None;
        }
        // A valid lease and projection can both outlast the original chart.
        let (_, clock): (Instant, &Arc<HistoryClock>) = first.reference_clock()?;
        if !clock.covers_coordinate(at) {
            return None;
        }
        agreement.check_closing_time(at).ok()?;
        Some(at)
    }

    /// Reconcile the same consumed ordinal under newly acquired authority.
    /// Both ages start at the original events. A pending operation stays
    /// pending. Refusal affects only handoff, never the historical decision.
    fn handoff_reading(
        &self,
        first: &ke::SourceHistory,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        feedback: &FixtureTerminalFeedback,
        floor: Instant,
        timing: &mut CatalogueTiming,
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Option<GuardedHandoff> {
        use ProtectedCorrectionObservation::{Acknowledged, Outstanding};
        let delivery: Option<time_core::FixtureRateReceipt> = match self.correction? {
            Acknowledged {
                ordinal, receipt, ..
            } => {
                if !matches!(feedback, FixtureTerminalFeedback::Settled { ordinal: current, .. } if *current == ordinal)
                {
                    return None;
                }
                Some(receipt)
            }
            Outstanding => None,
        };
        let sampled: Instant = timing
            .sample(
                #[cfg(test)]
                (inputs, CatalogueRead::Handoff),
            )
            .ok()?;
        if sampled < floor {
            return None;
        }
        let at: MonotonicNs = self.delivery_time(first, agreement, sampled)?;
        let correction: ProtectedCorrectionObservation = self.accounting(feedback, delivery, at)?;
        Some(GuardedHandoff {
            sampled,
            at,
            correction,
        })
    }

    /// Bind only an ordered effective end and acknowledgement to the fresh
    /// publication sample. Never age from an earlier operation's cursor.
    fn accounting(
        &self,
        feedback: &FixtureTerminalFeedback,
        delivery: Option<time_core::FixtureRateReceipt>,
        at: MonotonicNs,
    ) -> Option<ProtectedCorrectionObservation> {
        use ProtectedCorrectionObservation::{Acknowledged, Outstanding};
        match (feedback, delivery) {
            (FixtureTerminalFeedback::Unsettled, None) => Some(Outstanding),
            (
                FixtureTerminalFeedback::Settled {
                    ordinal,
                    observed_at,
                    retirement: None,
                    ..
                },
                Some(receipt),
            ) if *observed_at >= self.closing => {
                let receipt_age: MonotonicDurationNs = at.duration_since(*observed_at).ok()?;
                let movement_age: Option<MonotonicDurationNs> = match receipt.ended_at() {
                    Some(end) if end >= self.closing && end <= *observed_at => {
                        Some(at.duration_since(end).ok()?)
                    }
                    Some(_) => return None,
                    None => None,
                };
                Some(Acknowledged {
                    ordinal: *ordinal,
                    receipt_age,
                    movement_age,
                    receipt,
                })
            }
            _ => None,
        }
    }

    /// Only the first successful close with nonempty support publishes a
    /// comparison. A historical refusal leaves this decision intact and
    /// consumes the same opportunity as a successful comparison.
    /// Reconcile the terminal effect before releasing the same clock guard.
    /// Borrow only this pass's accepted operation for immediate readback.
    fn record_close<'close>(
        &mut self,
        clock: &'close mut HistoryClockClosing<'_>,
        prior: Option<PriorDifference<'_>>,
        feedback: FixtureTerminalFeedback,
        members: CatalogueOriginals<'_>,
    ) -> Option<&'close FixtureTerminalFeedback> {
        if let Some(pending) = prior
            && let Some(current) =
                self.operator_support()
                    .or_else(|| -> Option<FixtureOperatorSupport> {
                        self.calculation.estimate()?.operator_support()
                    })
            && current.bounds_q33().is_some()
            && clock.take_comparison()
        {
            self.settled = Some(match pending {
                Ok(value) => value.close(current, self.closing),
                Err(reason) => Err(reason),
            });
        }
        let movement: Option<CatalogueMovement> =
            CatalogueMovement::confirmed(&feedback, self, members);
        clock.record(feedback, self.closing, self.frequency(), movement)
    }

    /// Require complete votes and the same selected final position. A missing
    /// operator, duplicate nonvoter or interim change breaks continuity.
    fn unanimous_update(&self, last: usize) -> Option<&FixtureReferenceUpdate> {
        let update: &FixtureReferenceUpdate = self.reference_update()?;
        (last.checked_add(1) == Some(self.population)
            && update.principal_position() == Some(last)
            && self.roles.get(..self.population)?.iter().all(
                |role: &FixturePositionRole| -> bool {
                    *role == FixturePositionRole::OuterSupporter
                },
            ))
        .then_some(update)
    }

    /// Both ends must earn and learn a full estimate. An interval overlap or
    /// a retained score alone cannot change the next poll.
    fn learned(
        &self,
        last: usize,
        replacement: Option<usize>,
        round: u64,
    ) -> Option<&FixtureConditionedFrequency> {
        use time_core::FixtureCombinationSourceStatus::{Contributor, Principal};

        let update: &FixtureReferenceUpdate = self.unanimous_update(last)?;
        let estimate: &FixtureConditionedCombination = update.estimate()?;
        let support: FixtureOperatorSupport = estimate.operator_support()?;
        let (principal, rest): (
            &time_core::FixtureCombinationSourceStatus,
            &[time_core::FixtureCombinationSourceStatus],
        ) = estimate.statuses().split_last()?;
        if update.updated_position() != replacement
            || estimate.principal_position() != last
            || *principal != Principal
            || rest.len() != last
            || !rest.iter().all(
                |status: &time_core::FixtureCombinationSourceStatus| -> bool {
                    *status == Contributor
                },
            )
            || usize::from(support.working()) != self.population
            || support.budget() != FixtureOperatorFaultBudget::NoFaults
            || support.bounds_q33().is_none()
        {
            return None;
        }
        let model: &FixtureConditionedFrequency = self.frequency()?;
        let time_core::FixtureFrequencyAdmission::Accepted { emitted_round } = model.admission()
        else {
            return None;
        };
        (emitted_round.get() == round
            && self.emission()?.emitted_round() == emitted_round
            && model.closing_forecast().is_some())
        .then_some(model)
    }

    /// Report agreement at this particular close, including intermediate
    /// replacements. Principal selection and averaging do not change it.
    pub const fn agreement_kind(&self) -> ProtectedAgreementKind {
        ProtectedAgreementKind::from_comparison(&self.comparison)
    }

    /// Age at guarded close of the least recent supporting operator's latest
    /// measurement. Only a common inward tick yields an age. Projection,
    /// fitting and subsequent reads cannot renew these historical receipts.
    /// All input cutoffs still apply independently.
    #[must_use]
    pub const fn oldest_supporter_age_at_close(&self) -> Option<MonotonicDurationNs> {
        self.oldest_supporter_age
    }

    /// Age of the same supporting receipts at the guarded correction handoff.
    /// A missing witness or refused handoff has no age here. This historical
    /// reading cannot renew evidence or authorize the next operation.
    #[must_use]
    pub fn oldest_supporter_age_at_handoff(&self) -> Option<MonotonicDurationNs> {
        let at: MonotonicNs = self.handoff?.at;
        let age: MonotonicDurationNs = self.oldest_supporter_age?;
        // Recover the original receipt on the same chart. Subtracting host
        // instants separately can round differently across clock conversions.
        let received: u64 = self.closing.nanoseconds().checked_sub(age.nanoseconds())?;
        at.duration_since(MonotonicNs::new(received)).ok()
    }

    /// Common evaluation instant of the reported geometry.
    #[must_use]
    pub const fn projected_at(&self) -> Instant {
        self.projected
    }

    /// Closing time at which every projected input was still valid. The
    /// policy and mapping checks cover all original positions, even expired ones.
    #[must_use]
    pub const fn checked_at(&self) -> Instant {
        self.checked
    }

    /// Read the common projection on the original series' monotonic chart.
    #[must_use]
    pub const fn projection_coordinate(&self) -> MonotonicNs {
        self.projection
    }

    /// Read the closing coordinate checked against the projected inputs.
    #[must_use]
    pub const fn closing_coordinate(&self) -> MonotonicNs {
        self.closing
    }

    /// Earliest inclusive end of the projected inputs and any checked absence,
    /// including dissenters and nonvoting siblings. A horizon, distance limit or withdrawal can
    /// refuse earlier. This does not extend any original forecast or authorize
    /// use after the guarded check.
    #[must_use]
    pub const fn earliest_input_cutoff(&self) -> MonotonicNs {
        self.input_cutoff
    }

    /// Read the fixed-quorum result, including dissent and ambiguous contact.
    #[must_use]
    pub const fn comparison(&self) -> ProtectedHistoryComparison {
        self.comparison
    }

    /// Whether this comparison also requested principal scoring. A request
    /// with no guaranteed common tick has no selected series.
    #[must_use]
    pub const fn principal_requested(&self) -> bool {
        !matches!(
            self.calculation,
            OperatorCalculation::NotRequested | OperatorCalculation::Support(_)
        )
    }

    /// Read the standalone support request. Combined requests keep conditional
    /// evidence on each new estimate. See [`Self::reference_update`] for
    /// intermediate results and [`ManagedProtectedCatalogueReport::combined_estimate`]
    /// for completed passes.
    /// Empty support is a completed observation with no bounds.
    /// Neither a selected center nor permission to correct follows.
    #[must_use]
    pub const fn operator_support(&self) -> Option<FixtureOperatorSupport> {
        self.calculation.support().copied()
    }

    /// Whether the original pass requested a compatible supporter estimate.
    /// A completed disagreement still records the original request.
    #[must_use]
    pub const fn combination_requested(&self) -> bool {
        matches!(
            self.calculation,
            OperatorCalculation::Combined(_)
                | OperatorCalculation::Updated(_)
                | OperatorCalculation::NoCommonTick { combination: true }
        )
    }

    /// Inspect a credit-sensitive refresh. Positions refer to the entire
    /// original roster, including nonvoters. An update without an estimate
    /// never carries an old estimate forward. Other requests return none.
    #[must_use]
    pub const fn reference_update(&self) -> Option<&FixtureReferenceUpdate> {
        match &self.calculation {
            OperatorCalculation::Updated(update) => Some(update),
            _ => None,
        }
    }

    /// Inspect fresh support minus the forecast after a confirmed movement.
    /// Only the first successfully closed, nonempty support on the successor
    /// has a result. A historical refusal leaves fresh evidence intact. This
    /// difference grants no poll credit, fresh vote or correction authority.
    /// A refusal or a gap rules out a delay on this renewal.
    #[must_use]
    pub const fn settled_difference(
        &self,
    ) -> Option<Result<FixtureSettledDifference, FixtureConditionedCombinationError>> {
        self.settled
    }

    /// Inspect drift admission and the historical predictions at projection
    /// and checked close when requested. A newly learned reference may also
    /// compare operator support and the preceding forecast at projection.
    /// Its difference distinguishes renewed and retained outer supporters
    /// at the same original positions as this decision.
    /// Neither prediction nor difference grants a fresh vote or clock
    /// authority. A retained model keeps its original receive and epoch.
    #[must_use]
    pub const fn frequency(&self) -> Option<&FixtureConditionedFrequency> {
        self.frequency.as_ref()
    }

    /// Inspect historical reference admission for this comparison alone.
    /// A retained estimate or a projection of an earlier oscillator model
    /// cannot generate a second admission. This record grants no authority.
    #[must_use]
    pub const fn emission(&self) -> Option<&FixtureConditionedEmission> {
        self.emission.as_ref()
    }
}

impl fmt::Debug for ProtectedOperatorObservation {
    /// Omit local clock readings and comparison details.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ProtectedOperatorObservation { .. }")
    }
}

/// Selected before the first reservation. A collection-only pass has no request.
pub(in crate::nts_ke_experiment) struct CatalogueComparison {
    /// Same original setting even when fewer groups agree.
    pub(in crate::nts_ke_experiment) quorum: ConfiguredQuorum,
    /// Maximum extrapolation from every newest observation, including siblings.
    pub(in crate::nts_ke_experiment) horizon: MonotonicDurationNs,
    /// No implicit scoring parameters for an agreement-only request.
    pub(in crate::nts_ke_experiment) choice: Option<CatalogueChoice>,
}

impl CatalogueComparison {
    /// Bind the original quorum, projection span, contributor rules and
    /// absolute distance ceiling together before the first reservation.
    pub(in crate::nts_ke_experiment) const fn combination(
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        settings: FixtureConditionedCombinationParameters,
        limit: FixtureRootDistanceLimit,
    ) -> Self {
        Self {
            quorum,
            horizon,
            choice: Some(CatalogueChoice::Combine(settings, limit)),
        }
    }
}

/// The caller fixes the entire bounded workload before the first reservation.
#[derive(Clone, Copy)]
pub(in crate::nts_ke_experiment) enum CataloguePasses {
    /// Return after one attempt, as in the original catalogue API.
    One,
    /// Attempt one further acquisition only after a complete first pass.
    Pair,
    /// Check the entire population after each successive replacement.
    Refresh,
    /// Select an additional measurement pass in the controlled acquisition.
    #[cfg(test)]
    Confirm,
}

impl CataloguePasses {
    /// No ordinary Windows caller requests an extra series.
    const fn confirms(self) -> bool {
        match self {
            Self::One | Self::Pair | Self::Refresh => false,
            #[cfg(test)]
            Self::Confirm => true,
        }
    }

    /// All ordered passes use the same member-by-member comparison.
    const fn ordered(self) -> bool {
        matches!(self, Self::Refresh) || self.confirms()
    }

    /// Only ordered combination carries scores from one comparison to the next.
    const fn carries_scores(self, comparison: &CatalogueComparison) -> bool {
        self.ordered() && matches!(comparison.choice, Some(CatalogueChoice::Combine(..)))
    }

    /// Only a scored replacement starts with an original reference. Freeze
    /// that requirement independently of later losses of polling continuity.
    fn scored_predecessor<'pass>(
        self,
        request: Option<&CatalogueComparison>,
        previous: Option<&'pass ManagedProtectedCatalogueReport>,
    ) -> Option<&'pass ManagedProtectedCatalogueReport> {
        match request {
            Some(comparison) if self.carries_scores(comparison) => previous,
            _ => None,
        }
    }

    /// Preflight admits only standalone support and combination for ordered
    /// replacement. Bind the score owner only for the latter.
    fn step<'pass, 'chart>(
        self,
        comparison: &CatalogueComparison,
        sequence: &'pass mut ReferenceSequence<'chart>,
        original: &'chart OnceCell<(Instant, Arc<HistoryClock>)>,
        previous: Option<&ManagedProtectedCatalogueReport>,
        position: usize,
        supported_through: Option<MonotonicNs>,
    ) -> Option<ReferenceStep<'pass, 'chart>> {
        let end: RenewalEnd = if !self.confirms() {
            RenewalEnd::Terminal
        } else if previous.is_some_and(|pass: &ManagedProtectedCatalogueReport| -> bool {
            pass.intermediate.is_some()
        }) {
            RenewalEnd::Measurement
        } else {
            RenewalEnd::Continue
        };
        self.carries_scores(comparison).then_some(ReferenceStep {
            sequence,
            end,
            original,
            replacement: previous.is_some().then_some(position),
            supported_through,
        })
    }
}

impl CatalogueComparison {
    /// Use the actual score obligation selected before submission. Apply
    /// the original distance ceiling to every projected position.
    /// # Errors
    /// A scored renewal requires its original ceiling and live bindings.
    fn selection<'pass>(
        &self,
        members: CatalogueOriginals<'pass>,
        step: Option<&ReferenceStep<'_, '_>>,
        bindings: &'pass [Option<CatalogueBinding>],
    ) -> Result<HistorySelection<'pass>, ProtectedHistoryError> {
        let limit: Option<FixtureRootDistanceLimit> = match self.choice {
            Some(CatalogueChoice::Combine(_, limit) | CatalogueChoice::Support(_, limit)) => {
                Some(limit)
            }
            None | Some(CatalogueChoice::Rank(_)) => None,
        };
        let Some(progress) = step else {
            return Ok(HistorySelection::Working(members, limit, bindings));
        };
        let ceiling: FixtureRootDistanceLimit = limit.ok_or(ProtectedHistoryError::Core(
            FixtureConditionedError::Invariant,
        ))?;
        Ok(HistorySelection::Renewal(
            members,
            ceiling,
            bindings,
            progress.replacement,
        ))
    }
}

/// Two requested acquisitions on the same worker, observation and deadline.
/// A completed first pass remains historical even when later work is refused.
/// Both returned reports describe the outcome of the same observer close.
#[derive(Debug)]
#[must_use = "inspect both catalogue outcomes and their shared observer retirement"]
pub struct ManagedProtectedCataloguePairReport {
    /// The first pass, with at least one joined job on a successful return.
    first: ManagedProtectedCatalogueReport,
    /// Present even for a successor refused before the first submission.
    second: Option<ManagedProtectedCatalogueReport>,
    /// Only the controlled caller can preselect one extra measurement.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) confirmation: Option<ManagedProtectedCatalogueReport>,
}

impl ManagedProtectedCataloguePairReport {
    /// Validate the full selection and reserve all report slots before submission.
    /// # Errors
    /// Refuse a foreign or unusable selection, missing declarations on a grouped
    /// request or a capacity failure before opening any observer or worker.
    fn prepare(
        authority: &SourcePolicyAuthority,
        expected: &[SourceConfigurationSnapshot],
        request: Option<&CatalogueComparison>,
        passes: CataloguePasses,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        authority
            .check_protected_catalogue(expected)
            .map_err(SourceProtectedProbeFailure::from_source_policy)?;
        if !passes.ordered()
            && let Some(CatalogueChoice::Combine(settings, _)) =
                request.and_then(|request: &CatalogueComparison| -> Option<CatalogueChoice> {
                    request.choice
                })
            && settings.frequency_requested()
        {
            return Err(SourceProtectedProbeFailure::from_source_policy(
                SourcePolicyError::InvalidSelection,
            ));
        }
        if request.is_some()
            && expected
                .iter()
                .any(|source: &SourceConfigurationSnapshot| source.declared_operator().is_none())
        {
            return Err(SourceProtectedProbeFailure::from_source_policy(
                SourcePolicyError::InvalidSelection,
            ));
        }
        let quorum: Option<ConfiguredQuorum> =
            request.map(|settings: &CatalogueComparison| -> ConfiguredQuorum { settings.quorum });
        let first: ManagedProtectedCatalogueReport =
            ManagedProtectedCatalogueReport::reserve(expected.len(), quorum)?;
        let reserve_refresh =
            || -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
                let mut next: ManagedProtectedCatalogueReport =
                    ManagedProtectedCatalogueReport::reserve(first.population, quorum)?;
                let mut prefix: Vec<ProtectedOperatorObservation> = Vec::new();
                // Catalogue admission already established at least two positions.
                prefix
                    .try_reserve_exact(first.population - 1)
                    .map_err(|_| {
                        SourceProtectedProbeFailure::from_source_policy(
                            SourcePolicyError::Allocation,
                        )
                    })?;
                next.intermediate = Some(prefix);
                Ok(next)
            };
        let second: Option<ManagedProtectedCatalogueReport> = if passes.ordered() {
            match request.and_then(|request: &CatalogueComparison| -> Option<CatalogueChoice> {
                request.choice
            }) {
                Some(CatalogueChoice::Combine(..)) => {}
                Some(CatalogueChoice::Support(..)) if !passes.confirms() => {}
                _ => {
                    return Err(SourceProtectedProbeFailure::from_source_policy(
                        SourcePolicyError::InvalidSelection,
                    ));
                }
            }
            Some(reserve_refresh()?)
        } else if matches!(passes, CataloguePasses::Pair) {
            Some(ManagedProtectedCatalogueReport::reserve(
                first.population,
                quorum,
            )?)
        } else {
            None
        };
        #[cfg(test)]
        let confirmation: Option<ManagedProtectedCatalogueReport> =
            passes.confirms().then(reserve_refresh).transpose()?;
        Ok(Self {
            first,
            second,
            #[cfg(test)]
            confirmation,
        })
    }

    /// Borrow the initial pass, without refreshing its closing observation.
    #[must_use]
    pub const fn first(&self) -> &ManagedProtectedCatalogueReport {
        &self.first
    }

    /// No second report means the first pass blocked continuation.
    /// A present report can have an empty prefix and a precise interruption.
    #[must_use]
    pub const fn second(&self) -> Option<&ManagedProtectedCatalogueReport> {
        self.second.as_ref()
    }

    /// Borrow the historical decision after exactly `replaced` new positions.
    /// Only successful intermediate checks have entries. The first and final
    /// decisions and any interruption remain on their respective pass reports.
    #[must_use]
    pub fn intermediate_decision(&self, replaced: usize) -> Option<&ProtectedOperatorObservation> {
        self.second()?
            .intermediate
            .as_ref()?
            .get(replaced.checked_sub(1)?)
    }

    /// Pair each intermediate role with its actual original report, including
    /// untouched positions. The same prefix length identifies both lookups.
    /// Return nothing for a missing decision, either endpoint or an inconsistent
    /// table. Replaced positions always refer to the newer report.
    #[must_use]
    pub fn intermediate_members(
        &self,
        replaced: usize,
    ) -> Option<impl Iterator<Item = (&ManagedProtectedSeriesReport, FixturePositionRole)> + '_>
    {
        let decision: &ProtectedOperatorObservation = self.intermediate_decision(replaced)?;
        let members: CatalogueOriginals<'_> = CatalogueOriginals::replacing(
            self.second()?.series().get(..replaced)?,
            self.first().complete_series().ok()?,
        )?;
        let roles: &[FixturePositionRole] = decision.roles.get(..decision.population)?;
        (roles.len() == members.len()).then(|| members.iter().zip(roles.iter().copied()))
    }

    /// Verify the single-pass test selection and return its original report.
    /// # Panics
    /// A test for a single acquisition must never discard a successor.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn into_single(self) -> ManagedProtectedCatalogueReport {
        assert!(self.second.is_none());
        self.first
    }

    /// Run the same acquisition on each preallocated pass. Independent passes
    /// discard the old mappings. A refresh replaces them in catalogue order.
    /// # Errors
    /// Reject an unsupported width before any reservation or registration.
    /// # Panics
    /// In tests, require a requested transposition to change a retained gap.
    fn collect(
        &mut self,
        #[cfg(test)] transpose_absence: Option<usize>,
        mut acquire: impl FnMut(
            &mut ManagedProtectedCatalogueReport,
            Option<&ManagedProtectedCatalogueReport>,
            &mut [Option<CatalogueBinding>],
        ),
    ) -> Result<(), SourceProtectedProbeFailure> {
        let mut bindings: [Option<CatalogueBinding>; MAX_POSITIONS] =
            [const { None }; MAX_POSITIONS];
        let mappings: &mut [Option<CatalogueBinding>] =
            bindings.get_mut(..self.first.population).ok_or_else(|| {
                SourceProtectedProbeFailure::from_source_policy(SourcePolicyError::InvalidSelection)
            })?;
        acquire(&mut self.first, None, mappings);
        if let Some(next) = &mut self.second {
            if self.first.permits_successor(mappings) {
                if next.intermediate.is_none() {
                    mappings.fill_with(|| None);
                }
                #[cfg(test)]
                if let Some(position) = transpose_absence {
                    assert!(
                        mappings
                            .get_mut(position)
                            .and_then(Option::as_mut)
                            .is_some_and(CatalogueBinding::transpose_absence)
                    );
                }
                acquire(next, Some(&self.first), mappings);
            } else {
                self.second = None;
            }
        }
        #[cfg(test)]
        if let Some(last) = &mut self.confirmation {
            if let Some(previous) = self.second.as_ref()
                && previous.permits_successor(mappings)
            {
                acquire(last, Some(previous), mappings);
            } else {
                self.confirmation = None;
            }
        }
        Ok(())
    }

    /// Record the single observer retirement on every attempted pass, even
    /// when the first position after movement never reached submission.
    fn record_close(&mut self, close: Option<NonZeroU32>) {
        self.first.close_error = close;
        if self.first.series.is_empty()
            && let Some(failure) = &mut self.first.interruption
        {
            failure.worker.cleanup.unregistration_error = close;
        }
        if let Some(next) = &mut self.second {
            next.close_error = close;
        }
        #[cfg(test)]
        if let Some(last) = &mut self.confirmation {
            last.close_error = close;
        }
    }

    /// Preserve the first refusal and attach the independent close result.
    /// # Errors
    /// Return the original worker or setup failure if no job was collected.
    fn finish(mut self, close: Option<NonZeroU32>) -> Result<Self, SourceProtectedProbeFailure> {
        self.record_close(close);
        if self.first.series.is_empty()
            && let Some(failure) = self.first.interruption.take()
        {
            return Err(failure);
        }
        Ok(self)
    }
}

/// Original joined series in catalogue order and any separate interruption.
/// A packet refusal remains the terminal outcome of its own series. A later
/// preparation, submission or collection refusal cannot erase the prefix.
/// No current timing, operator independence or permission to correct follows.
#[must_use = "inspect each joined series, interruptions and observer closure"]
pub struct ManagedProtectedCatalogueReport {
    /// Exact preflight population, also bounding the retained series allocation.
    population: usize,
    /// Original request, retained even if no position could be submitted.
    quorum: Option<ConfiguredQuorum>,
    /// Only successfully collected reports, including terminal packet refusals.
    series: Vec<ManagedProtectedSeriesReport>,
    /// First failure outside an ordinary joined report.
    interruption: Option<SourceProtectedProbeFailure>,
    /// Separate closing outcome. Collection and cleanup never rewrite it.
    decision: Option<Result<ProtectedOperatorObservation, ProtectedHistoryError>>,
    /// Successful checks before the final replacement, only on a refresh.
    intermediate: Option<Vec<ProtectedOperatorObservation>>,
    /// Observer close is independent of the original packet or worker result.
    close_error: Option<NonZeroU32>,
}

impl ManagedProtectedCatalogueReport {
    /// Inspect the adjacent complete acquisitions once. Require the same original
    /// definitions and negotiated peers, then carry each inclusive cutoff
    /// only as far as the very next comparison. A fresh final estimate must
    /// never hide a gap in an input it replaced.
    fn supported_through(
        &self,
        continuous: Option<&Self>,
        prior_round: Option<u64>,
    ) -> Option<MonotonicNs> {
        let first: &Self = continuous?;
        let last: usize = self.population.checked_sub(1)?;
        let prior: &[ProtectedOperatorObservation] = self.intermediate.as_deref()?;
        if self.series.len() != self.population
            || first.series.len() != self.population
            || prior.len() != last
        {
            return None;
        }
        for (old, new) in first.series.iter().zip(&self.series) {
            if old.first_nak_at().is_some()
                || new.first_nak_at().is_some()
                || !old.configuration().same_configuration(new.configuration())
                || old.committed_terminal()?.0.peer_endpoint()
                    != new.committed_terminal()?.0.peer_endpoint()
            {
                return None;
            }
        }
        let initial: &ProtectedOperatorObservation = first.decision.as_ref()?.as_ref().ok()?;
        initial.learned(
            last,
            first.intermediate.is_some().then_some(last),
            prior_round?,
        )?;
        // The next model already includes this support. Agreement with
        // that model cannot erase a failed or disjoint first comparison
        // with the forecast from before the movement.
        if let Some(result) = initial.settled_difference() {
            let prior: FixtureSettledDifference = result.ok()?;
            if !SupportedPoll::overlaps(prior.bounds_q33()) {
                return None;
            }
        }
        let mut through: MonotonicNs = initial.input_cutoff;
        for (index, decision) in prior.iter().enumerate() {
            let update: &FixtureReferenceUpdate = decision.unanimous_update(last)?;
            if decision.closing > through
                || update.updated_position() != Some(index)
                || update.kind()
                    != time_core::FixturePrincipalOutcomeKind::RetainedWithoutNewEstimate
            {
                return None;
            }
            through = decision.input_cutoff;
        }
        Some(through)
    }

    /// Reserve the full checked population before acquiring a worker or observer.
    /// # Errors
    /// Preserve allocation failure, including for a predeclared second pass.
    fn reserve(
        population: usize,
        quorum: Option<ConfiguredQuorum>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let mut series: Vec<ManagedProtectedSeriesReport> = Vec::new();
        series.try_reserve_exact(population).map_err(|_| {
            SourceProtectedProbeFailure::from_source_policy(SourcePolicyError::Allocation)
        })?;
        Ok(Self {
            population,
            quorum,
            series,
            interruption: None,
            decision: None,
            intermediate: None,
            close_error: None,
        })
    }

    /// A completed comparison may include checked absences or disagreement.
    /// Match each absence to its original binding before releasing the pass.
    /// A bare collection requires uniform admissions and ordered originals.
    /// Individual refusals alone cannot establish the order of the joined reads.
    fn permits_successor(&self, bindings: &[Option<CatalogueBinding>]) -> bool {
        let Ok(members) = self.complete_series() else {
            return false;
        };
        if self.quorum.is_some() {
            let Some(roles) = self.operator_members() else {
                return false;
            };
            if roles.len() != bindings.len() {
                return false;
            }
            for ((member, role), binding) in roles.zip(bindings) {
                let Some(original): Option<&CatalogueBinding> = binding.as_ref() else {
                    return false;
                };
                if !original.matches_member(member, role) {
                    return false;
                }
            }
            return true;
        }
        let Some(first) = members
            .first()
            .and_then(ManagedProtectedSeriesReport::first)
        else {
            return false;
        };
        let expected: ProtectedReceiptAdmission = first.admission();
        if self.decision.is_some()
            || !matches!(
                expected,
                ProtectedReceiptAdmission::HistoryCommitted
                    | ProtectedReceiptAdmission::MappingUnavailable
            )
        {
            return false;
        }
        members.iter().all(|member: &ManagedProtectedSeriesReport| {
            if !member.ordered_acquisition()
                || (expected == ProtectedReceiptAdmission::MappingUnavailable
                    && member.unmapped.is_none())
            {
                return false;
            }
            member.completed_series().is_some_and(
                |originals: [&ManagedProtectedReceipt; 3]| -> bool {
                    originals
                        .into_iter()
                        .all(|receipt: &ManagedProtectedReceipt| -> bool {
                            receipt.admission() == expected
                        })
                },
            )
        })
    }

    /// Recheck the full original selection and all endpoint epochs together at
    /// the handoff. Drop this guard before work. Each send must still reauthorize.
    /// # Errors
    /// Preserve the first unavailable, withdrawn or stale policy decision.
    fn check_handoff(
        series: &[ManagedProtectedSeriesReport],
        authority: &SourcePolicyAuthority,
    ) -> Result<(), SourceProtectedProbeFailure> {
        let policy: PolicyGuard<'_> =
            authority
                .catalogue_policy()
                .map_err(|error: ProtectedHistoryError| match error {
                    ProtectedHistoryError::Policy(reason) => {
                        SourceProtectedProbeFailure::from_source_policy(reason)
                    }
                    _ => SourceProtectedProbeFailure::from_run_failure(RunFailed::Preparation(
                        Failed::from(Failure::Control),
                    )),
                })?;
        for member in series {
            member
                .check_catalogue_receipts(&policy)
                .map_err(SourceProtectedProbeFailure::from_source_policy)?;
        }
        Ok(())
    }

    /// Keep a joined member or the first failure, and return whether another
    /// member may start. The caller reserved the entire catalogue up front.
    #[must_use]
    fn record_member(
        &mut self,
        outcome: Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure>,
    ) -> bool {
        match outcome {
            Ok(member_report) => {
                let complete: bool = member_report.completed_series().is_some();
                self.series.push(member_report);
                complete
            }
            Err(failure) => {
                self.interruption = Some(failure);
                false
            }
        }
    }

    /// Evaluate after the last job, a collection failure, or each successful
    /// refresh. Drop every per-job guard before locking the whole catalogue.
    /// Stop at the first refusal. Only a successful intermediate close permits
    /// another replacement. The acquisition retains readings even on refusal.
    #[must_use]
    fn check_population(
        &mut self,
        complete: bool,
        previous: Option<&Self>,
        evaluate: impl FnOnce(
            CatalogueOriginals<'_>,
        ) -> Result<ProtectedOperatorObservation, ProtectedHistoryError>,
    ) -> bool {
        let terminal: bool = !complete || self.series.len() == self.population;
        let members: Result<CatalogueOriginals<'_>, ProtectedHistoryError> = if terminal {
            self.complete_series().map(CatalogueOriginals::whole)
        } else if self.intermediate.is_some() {
            previous
                .and_then(|first: &Self| CatalogueOriginals::replacing(&self.series, &first.series))
                .ok_or(ProtectedHistoryError::Policy(
                    SourcePolicyError::InvalidSelection,
                ))
        } else {
            return true;
        };
        let result: Result<ProtectedOperatorObservation, ProtectedHistoryError> =
            members.and_then(evaluate);
        if !terminal
            && let Some(intermediate) = &mut self.intermediate
            && let Ok(observation) = result
        {
            intermediate.push(observation);
            return true;
        }
        self.decision = Some(result);
        false
    }

    /// Number of original positions requested, including any unstarted tail.
    #[must_use]
    pub const fn population(&self) -> usize {
        self.population
    }

    /// Original joined reports. A short slice never denotes a smaller population.
    #[must_use]
    pub fn series(&self) -> &[ManagedProtectedSeriesReport] {
        &self.series
    }

    /// Failure at the first uncollected position, including abnormal retirement.
    #[must_use]
    pub const fn interruption(&self) -> Option<&SourceProtectedProbeFailure> {
        self.interruption.as_ref()
    }

    /// A joined prefix can precede a failed collection. Release the shared
    /// frame only after both the worker and the one observer retired.
    pub(crate) fn permits_cadence_release(&self) -> bool {
        self.power_unregistration_error().is_none()
            && self
                .interruption()
                .is_none_or(SourceProtectedProbeFailure::permits_cadence_release)
    }

    /// An invalidated idle interval at activation, before the next submission.
    #[must_use]
    pub const fn idle_interruption(&self) -> Option<ManagedPowerObservation> {
        match &self.interruption {
            Some(refusal) => refusal.idle_interruption(),
            None => None,
        }
    }

    /// Sole observer's actual unregistration status, independent of packet work.
    #[must_use]
    pub const fn power_unregistration_error(&self) -> Option<NonZeroU32> {
        self.close_error
    }

    /// Original minimum and terminal agreement, or `None` for collection only.
    /// A refusal never supplies a working count. An impossible configured
    /// quorum can fail before histories open. Once opened, invalid positions
    /// take precedence over a short count. Inspect [`Self::operator_decision`]
    /// for the exact refusal or the original threshold and geometry.
    #[must_use]
    pub const fn quorum_status(&self) -> Option<(ConfiguredQuorum, ProtectedAgreementKind)> {
        let Some(quorum): Option<ConfiguredQuorum> = self.quorum else {
            return None;
        };
        let kind: ProtectedAgreementKind = match &self.decision {
            Some(Ok(observation)) => observation.agreement_kind(),
            Some(Err(ProtectedHistoryError::Core(FixtureConditionedError::Quorum(
                QuorumError::InsufficientWorkingGroups,
            )))) => ProtectedAgreementKind::InsufficientGroups,
            Some(Err(_)) | None => ProtectedAgreementKind::AvailabilityUnknown,
        };
        Some((quorum, kind))
    }

    /// The original in-pass observation or its refusal. Only a collection-only
    /// request returns `None`. A completed comparison can report disagreement.
    /// An excessive peer delay on a complete renewal refuses the comparison
    /// before closing. Its retained predecessor cannot supply the missing fit.
    /// A successful close covers every original mapping, even a nonvoter's.
    /// Later historical queries never replace or refresh this result.
    #[must_use]
    pub const fn operator_decision(
        &self,
    ) -> Option<Result<ProtectedOperatorObservation, ProtectedHistoryError>> {
        self.decision
    }

    /// Borrow the initial principal selected at the original comparison.
    /// For renewals inspect the observation's reference update instead.
    /// No selection survives a refused close. Inspect [`Self::operator_decision`]
    /// to distinguish a refusal, absent request or missing guaranteed overlap.
    /// This historical choice carries no current authority or clock effect.
    #[must_use]
    pub fn initial_principal(&self) -> Option<&ManagedProtectedSeriesReport> {
        let observation: &ProtectedOperatorObservation = self.decision.as_ref()?.as_ref().ok()?;
        let index: usize = match &observation.calculation {
            OperatorCalculation::Selected(index) => *index,
            OperatorCalculation::Combined(estimate) => estimate.principal_position(),
            OperatorCalculation::Updated(update) => {
                if update.updated_position().is_some() {
                    return None;
                }
                update.principal_position()?
            }
            OperatorCalculation::NotRequested
            | OperatorCalculation::Support(_)
            | OperatorCalculation::NoCommonTick { .. } => return None,
        };
        self.series.get(index)
    }

    /// Borrow a new estimate only from a successful close. Its statuses
    /// follow the complete original series order of [`Self::operator_members`].
    /// Any requested displacement includes the original dissenters' intervals
    /// at projection. A valid fit can still have empty conditional support.
    /// No physical accuracy, fresh grant or permission to correct follows.
    #[must_use]
    pub fn combined_estimate(&self) -> Option<&FixtureConditionedCombination> {
        let observation: &ProtectedOperatorObservation = self.decision.as_ref()?.as_ref().ok()?;
        observation.calculation.estimate()
    }

    /// Borrow every original series with its role at the grouped decision.
    /// Completed disagreement still lists representatives and siblings.
    /// A missing stamp or a definite leap contradiction can leave a
    /// checked nonvoter. Expired measured history has a separate role.
    /// For collection alone or a refusal, inspect [`Self::operator_decision`].
    /// An outer supporter need not share a guaranteed common tick.
    #[must_use = "inspect the original series and their comparison roles"]
    pub fn operator_members(
        &self,
    ) -> Option<
        impl ExactSizeIterator<Item = (&ManagedProtectedSeriesReport, FixturePositionRole)> + '_,
    > {
        let observation: &ProtectedOperatorObservation = self.decision.as_ref()?.as_ref().ok()?;
        let roles: &[FixturePositionRole] = observation.roles.get(..observation.population)?;
        if roles.len() != self.series.len() {
            return None;
        }
        Some(self.series.iter().zip(roles.iter().copied()))
    }

    /// Compare every position from this pass at one laboratory instant.
    /// Multiple positions of one operator remain separate in this geometry.
    /// History is read under the full set of slot guards. This checks historical
    /// geometry only. Inspect observer cleanup separately.
    /// # Errors
    /// Refuse a partial pass, missing admission, replaced fit, another catalogue,
    /// contention or any ordinary Core comparison refusal. No history is changed.
    pub fn compare_at(
        &self,
        authority: &SourcePolicyAuthority,
        at: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
    ) -> Result<ProtectedHistoryComparison, ProtectedHistoryError> {
        authority.compare_selected_history(
            at,
            horizon,
            quorum,
            HistorySelection::Positions(self.complete_series()?),
        )
    }

    /// Compare the first configured position of each declared operator. All
    /// original positions must still project and retain their issued revision.
    /// This is historical comparison only, with no provider independence claim.
    /// # Errors
    /// Preserve ordinary pass refusals. Also refuse missing declarations, a
    /// changed definition, or too few distinct groups for the saved quorum.
    pub fn compare_operators_at(
        &self,
        authority: &SourcePolicyAuthority,
        at: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
    ) -> Result<ProtectedHistoryComparison, ProtectedHistoryError> {
        authority.compare_selected_history(
            at,
            horizon,
            quorum,
            HistorySelection::Operators(CatalogueOriginals::whole(self.complete_series()?)),
        )
    }

    /// Return the whole original pass for either numerical interpretation.
    /// # Errors
    /// No interrupted prefix can be used as a smaller population.
    fn complete_series(&self) -> Result<&[ManagedProtectedSeriesReport], ProtectedHistoryError> {
        if self.series.len() != self.population || self.interruption.is_some() {
            return Err(ProtectedHistoryError::Policy(
                SourcePolicyError::InvalidSelection,
            ));
        }
        Ok(&self.series)
    }
}

impl fmt::Debug for ManagedProtectedCatalogueReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ManagedProtectedCatalogueReport")
            .field("population", &self.population)
            .field("collected", &self.series.len())
            .finish_non_exhaustive()
    }
}

/// Live observation edges of one catalogue decision.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::nts_ke_experiment) enum CatalogueRead {
    /// Before projecting any member.
    Projection,
    /// Under all original gates after projection.
    Closing,
    /// After terminal reconciliation, still under the same guards.
    Accounting,
    /// A test can deliver a withdrawal after release, before reacquisition.
    Released,
    /// Under the renewed authority and shared terminal guard.
    Handoff,
}

/// Tests inspect a staged calculation only for the duration of this call.
#[cfg(test)]
type StagingObserver<'a> =
    dyn FnMut(Option<&FixtureConditionedCombination>, Option<&FixtureOperatorSupport>) + 'a;

#[cfg(test)]
pub(in crate::nts_ke_experiment) use crate::nts_ke_experiment::receiving::history::ReferenceTurn;

/// Observe committed facts and, only on the last replacement, the single
/// scoped Core handoff. Neither the report nor a test can retain the permit.
#[cfg(test)]
pub(in crate::nts_ke_experiment) type ReferenceObserver<'a> =
    dyn Fn(&ProtectedOperatorObservation, Option<ReferenceTurn<'_, '_>>) + 'a;

/// The issued clock, closing reading and historical delivery of one handoff.
/// Pass the three together to both controlled successor installations.
#[cfg(all(test, any(windows, target_os = "linux")))]
pub(in crate::nts_ke_experiment) type CatalogueInstallation =
    (Arc<HistoryClock>, Instant, time_core::FixtureRateReceipt);

/// The caller must distinguish a new clock from a new measurement request.
/// Only an acknowledged movement can issue a successor. A new request reuses
/// the same observer and cutoff without reapplying a delivery.
#[cfg(all(test, any(windows, target_os = "linux")))]
pub(in crate::nts_ke_experiment) enum CatalogueTransition<'a> {
    /// Install the sole clock issued by the actual guarded handoff.
    Successor(
        time_core::FixtureChartFrames,
        &'a mut dyn FnMut(CatalogueInstallation),
    ),
    /// Inspect the joined gap before explicitly choosing fresh work.
    /// Declining spends no attempt and leaves the result absent.
    Request(&'a mut dyn FnMut(&ManagedProtectedCataloguePairReport) -> bool),
}

/// One bounded continuation. An early refusal cannot erase an earlier pair.
#[cfg(all(test, any(windows, target_os = "linux")))]
pub(in crate::nts_ke_experiment) struct CatalogueContinuation<'a> {
    /// Never infer a request from a failed measurement or a missing successor.
    pub(in crate::nts_ke_experiment) transition: CatalogueTransition<'a>,
    /// Absent before preflight. Admission refusal is distinct from an
    /// interruption of an already admitted acquisition.
    pub(in crate::nts_ke_experiment) result:
        &'a mut Option<Result<ManagedProtectedCataloguePairReport, ProtectedReceiptAdmission>>,
}

#[cfg(all(test, any(windows, target_os = "linux")))]
impl CatalogueContinuation<'_> {
    /// Return the actual joined predecessor, including its latest processing
    /// floor. Refusing a new request makes no change to the existing watch.
    /// # Errors
    /// Reject an incomplete pass, lost handoff or a mismatched successor.
    fn begin<'pass>(
        &mut self,
        authority: &SourcePolicyAuthority,
        reports: &'pass ManagedProtectedCataloguePairReport,
        original: &OnceCell<(Instant, Arc<HistoryClock>)>,
        expected: &[SourceConfigurationSnapshot],
    ) -> Result<Option<&'pass ManagedProtectedCatalogueReport>, ProtectedReceiptAdmission> {
        let (frames, install): (
            time_core::FixtureChartFrames,
            &mut dyn FnMut(CatalogueInstallation),
        ) = match &mut self.transition {
            CatalogueTransition::Successor(frames, install) => (*frames, *install),
            CatalogueTransition::Request(request) => {
                let gap: &ManagedProtectedCatalogueReport = reports.first();
                if reports.second().is_some()
                    || gap.series.len() != expected.len()
                    || gap.interruption().is_some()
                    || gap.idle_interruption().is_some()
                    || !matches!(
                        gap.operator_decision(),
                        Some(Err(ProtectedHistoryError::Policy(SourcePolicyError::Stale)))
                    )
                    || !gap
                        .series
                        .iter()
                        .any(|series: &ManagedProtectedSeriesReport| -> bool {
                            series.unmeasured_admission()
                                == Some(Err(ProtectedReceiptAdmission::ForeignMapping))
                        })
                {
                    return Err(ProtectedReceiptAdmission::MappingUnavailable);
                }
                return Ok(request(reports).then_some(gap));
            }
        };
        let Some(Ok(ProtectedOperatorObservation {
            handoff:
                Some(GuardedHandoff {
                    sampled: through,
                    correction:
                        ProtectedCorrectionObservation::Acknowledged {
                            movement_age: Some(_),
                            receipt,
                            ..
                        },
                    ..
                }),
            ..
        })) = reports
            .second
            .as_ref()
            .and_then(|last: &ManagedProtectedCatalogueReport| last.decision.as_ref())
        else {
            return Err(ProtectedReceiptAdmission::MappingUnavailable);
        };
        let (_, clock): &(Instant, Arc<HistoryClock>) = original
            .get()
            .ok_or(ProtectedReceiptAdmission::MappingUnavailable)?;
        let next: Arc<HistoryClock> =
            clock.issue_successor(authority, frames, Some((expected, *through)))?;
        install((next, *through, *receipt));
        Ok(reports.second())
    }
}

/// Select the original evidence once per authorized job, including renewals.
/// The Windows laboratory has no qualified issuer. Only the controlled caller
/// can script observations or supply evidence today.
pub(in crate::nts_ke_experiment) struct CatalogueInputs<'a> {
    /// Return this position's original lease to the collector before reservation.
    /// Only the controlled caller may script job timing on the authorized config.
    pub(in crate::nts_ke_experiment) prepare:
        &'a mut dyn FnMut(usize, &mut ke::Config) -> Option<HistoryMappingLease>,
    /// Bind native observations to the original joined allocations.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) capture: &'a dyn Fn(
        ke::receiving::ManagedReceivingContext,
        &job::ReceivingOutcome,
    )
        -> ke::receiving::ManagedReceivingContext,
    /// A bounded script may replace the guarded readings in tests.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) read: Option<&'a mut dyn FnMut(CatalogueRead) -> Instant>,
    /// Observe staging before a test changes authority.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) before_close: Option<&'a mut StagingObserver<'a>>,
    /// Observe a committed score transition while the actual guards are held.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) after_reference: Option<&'a ReferenceObserver<'a>>,
    /// Change only this retained nonvoter's receipt order after the first pass.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) transpose_absence: Option<usize>,
    /// At most two more pairs on the same registration and deadline.
    /// Initial capacity alone never authorizes a further request.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) continuation: Option<[CatalogueContinuation<'a>; 2]>,
}

#[cfg(any(windows, all(test, target_os = "linux")))]
impl<'a> CatalogueInputs<'a> {
    /// Bind a fresh per-position issuer and use the original native inputs
    /// unless the test caller explicitly supplies a capture edge.
    pub(in crate::nts_ke_experiment) fn series(
        prepare: &'a mut dyn FnMut(usize, &mut ke::Config) -> Option<HistoryMappingLease>,
        #[cfg(test)] capture: &'a dyn Fn(
            ke::receiving::ManagedReceivingContext,
            &job::ReceivingOutcome,
        ) -> ke::receiving::ManagedReceivingContext,
    ) -> Self {
        Self {
            prepare,
            #[cfg(test)]
            capture,
            #[cfg(test)]
            read: None,
            #[cfg(test)]
            before_close: None,
            #[cfg(test)]
            after_reference: None,
            #[cfg(test)]
            transpose_absence: None,
            #[cfg(test)]
            continuation: None,
        }
    }
}

impl CatalogueInputs<'_> {
    /// Sample once at the actual edge, with a scripted input only on request.
    #[cfg(test)]
    fn observe(&mut self, edge: CatalogueRead) -> Instant {
        match &mut self.read {
            Some(read) => read(edge),
            None => Instant::now(),
        }
    }

    /// Select this member's original lease independently of the worker inputs.
    fn configure(
        &mut self,
        index: usize,
        mut config: ke::Config,
    ) -> (ke::Config, Option<HistoryMappingLease>) {
        let mapping: Option<HistoryMappingLease> = (self.prepare)(index, &mut config);
        (config, mapping)
    }
}

impl<'pass> PairPreparation<'pass> {
    /// Bind a position to the preceding joined job and greatest observation.
    /// Only the first member of a repeated pass inherits the earlier tail.
    fn catalogue(
        chart: &'pass Arc<ProtectedPairChart>,
        prefix: &'pass [ManagedProtectedSeriesReport],
        handoff: Option<&'pass ManagedProtectedCatalogueReport>,
        history_floor: Option<Instant>,
    ) -> Self {
        let last: Option<&ManagedProtectedSeriesReport> =
            prefix.last().or_else(|| handoff?.series.last());
        Self {
            chart,
            preceding: last.map(Preceding::Series),
            history_floor,
        }
    }
}

/// Move this position's original revision to the receiver before reserving
/// the worker. Absence permits collection only. Never borrow an earlier pass's
/// binding or request a newer revision on the way to Core.
/// # Errors
/// Preserve an idle power failure and drop the dormant reservation before
/// returning. No worker runs and no spent source identity is restored.
fn prepare_position<'target>(
    (config, mapping): (ke::Config, Option<HistoryMappingLease>),
    cutoff: Instant,
    worker: &job::ManagedWorker,
    target: &'target PowerTarget,
    member: PairPreparation<'_>,
    attempt: &mut SourceAttempt<'_>,
) -> Result<ke::ManagedObservedJob<'target>, SourceProtectedProbeFailure> {
    let job: ke::ManagedObservedJob<'_> = ke::prepare_managed_observed(
        config,
        Some(cutoff),
        worker,
        target,
        Some(member),
        mapping,
        Some(attempt),
    )
    .map_err(SourceProtectedProbeFailure::from_observer_start)?;
    let idle: ManagedPowerObservation = job.active.preceding_idle();
    if idle != ManagedPowerObservation::NoEventObserved {
        return Err(SourceProtectedProbeFailure::from_idle(idle));
    }
    Ok(job)
}

#[cfg(any(windows, all(test, target_os = "linux")))]
impl ControlledCadence<'_> {
    /// Request one protected series, then at most one on a different saved
    /// revision of the same controlled schedule. Both use the original
    /// process slot and observer, with separate due, cutoff and worker checks.
    ///
    /// After a complete first job, advance the original fixture clock and
    /// return the issuer's exact update and observation. Keep this synchronous
    /// callback bounded and retain the update for reconciliation. The second
    /// cutoff cannot exceed the original. Inspect both receipts and observer
    /// close even on refusal. This entry polls immediately. A future claim
    /// returns Early and the owner retires. For one bounded wait use
    /// [`Self::trigger_nts_protected_change_at_due`].
    ///
    /// Forward the outcome to the owner that reconciles both receipts.
    ///
    /// ```no_run
    /// #![deny(unused_must_use)]
    /// use nevrotick_engine::SourcePolicyAuthority;
    /// use nevrotick_engine::cadence::{
    ///     CadenceChange, CadenceRefusal, ControlledCadence, ControlledCadenceClock,
    /// };
    /// type Attempt<'a, 's> = (
    ///     &'a mut ControlledCadence<'s>,
    ///     &'a mut ControlledCadenceClock,
    ///     &'a SourcePolicyAuthority,
    /// );
    /// fn wrapper(attempt: Attempt<'_, '_>) -> CadenceChange {
    ///     let (driver, clock, authority): Attempt<'_, '_> = attempt;
    ///     driver.trigger_nts_protected_change(clock, authority, |_| Err(CadenceRefusal::Observation))
    /// }
    /// pub fn forward(attempt: Attempt<'_, '_>) -> CadenceChange {
    ///     wrapper(attempt)
    /// }
    /// ```
    ///
    /// Ignoring the outcome through an unannotated wrapper is diagnosed.
    ///
    /// ```compile_fail
    /// #![deny(unused_must_use)]
    /// use nevrotick_engine::SourcePolicyAuthority;
    /// use nevrotick_engine::cadence::{
    ///     CadenceChange, CadenceRefusal, ControlledCadence, ControlledCadenceClock,
    /// };
    /// type Attempt<'a, 's> = (
    ///     &'a mut ControlledCadence<'s>,
    ///     &'a mut ControlledCadenceClock,
    ///     &'a SourcePolicyAuthority,
    /// );
    /// fn wrapper(attempt: Attempt<'_, '_>) -> CadenceChange {
    ///     let (driver, clock, authority): Attempt<'_, '_> = attempt;
    ///     driver.trigger_nts_protected_change(clock, authority, |_| Err(CadenceRefusal::Observation))
    /// }
    /// pub fn discard(attempt: Attempt<'_, '_>) {
    ///     wrapper(attempt);
    /// }
    /// ```
    #[cfg(windows)]
    pub fn trigger_nts_protected_change<'update>(
        &mut self,
        clock: &mut ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        )
            -> Result<(&'update CadenceUpdate, CadenceObservation), CadenceRefusal>,
    ) -> CadenceChange {
        self.windows_change(
            (clock, None),
            authority,
            |at: &mut ControlledCadenceClock| {
                let (update, saved): (&CadenceUpdate, CadenceObservation) = replace(at)?;
                Ok(CadenceSuccessor::Saved(update, saved))
            },
            false,
        )
    }

    /// Like [`Self::trigger_nts_protected_change`], but keep the original
    /// worker and observer until the installed successor is due. This
    /// synchronous fixture can wait once for at most 60 seconds within the
    /// original cutoff. A longer requested wait returns Early without a
    /// spend. A late wake spends the claim without submitting another job.
    /// Inspect both receipts and the shared close. No automatic repetition,
    /// prompt cancellation during sleep, native mapping or clock write.
    #[cfg(windows)]
    pub fn trigger_nts_protected_change_at_due<'update>(
        &mut self,
        clock: &mut ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        )
            -> Result<(&'update CadenceUpdate, CadenceObservation), CadenceRefusal>,
    ) -> CadenceChange {
        self.windows_change(
            (clock, None),
            authority,
            |at: &mut ControlledCadenceClock| {
                let (update, saved): (&CadenceUpdate, CadenceObservation) = replace(at)?;
                Ok(CadenceSuccessor::Saved(update, saved))
            },
            true,
        )
    }

    /// Run the current due series. After its successful join, request
    /// permission for exactly one more series on the existing policy grid.
    /// The callback must return the original issuer and installed update.
    /// A refusal leaves the first result on the driver. A valid continuation
    /// transfers it with the next claim's identity and waits at most 60 seconds
    /// within the original cutoff. Missed periods never queue extra work.
    ///
    /// As with [`Self::trigger_nts_protected_change_at_due`], inspect both
    /// outcomes and retirement. No native mapping or clock write is supplied.
    #[cfg(windows)]
    pub fn trigger_nts_protected_next_period<'update>(
        &mut self,
        clock: &mut ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        authorize: impl FnOnce() -> Result<
            (&'update CadencePolicyIssuer, &'update CadenceUpdate),
            CadenceRefusal,
        >,
    ) -> CadenceChange {
        self.windows_change(
            (clock, None),
            authority,
            |_: &mut ControlledCadenceClock| {
                let (issuer, update): (&CadencePolicyIssuer, &CadenceUpdate) = authorize()?;
                Ok(CadenceSuccessor::Period(issuer, update))
            },
            true,
        )
    }

    /// Spend the original occurrence on one explicit protected check, even
    /// before its installed due time. Require its issuer and exact update.
    /// The request supplies no destination, timestamp, new cutoff or edit.
    /// Existing holds and peer restrictions still apply. A replay cannot
    /// spend a subsequent occurrence. Inspect both results and the shared close.
    ///
    /// Only a separate approval after the first successful join can retain
    /// this worker for the next future tick on the unchanged grid. Returning
    /// an error keeps the first receipt on the driver. The same wait bound,
    /// synchronous cleanup and mapping limits as
    /// [`Self::trigger_nts_protected_next_period`] apply.
    #[cfg(windows)]
    pub fn request_nts_protected_check(
        &mut self,
        clock: &mut ControlledCadenceClock,
        authority: &SourcePolicyAuthority,
        issuer: &CadencePolicyIssuer,
        update: &CadenceUpdate,
        authorize_next: impl FnOnce() -> Result<(), CadenceRefusal>,
    ) -> CadenceChange {
        self.windows_change(
            (clock, Some((issuer, update))),
            authority,
            |_: &mut ControlledCadenceClock| {
                authorize_next()?;
                Ok(CadenceSuccessor::Period(issuer, update))
            },
            true,
        )
    }

    /// All modes share the Windows slot, observer, clock reader and
    /// unmapped acquisition.
    #[cfg(windows)]
    fn windows_change<'update>(
        &mut self,
        start: (&mut ControlledCadenceClock, Option<CadenceRequest<'_>>),
        authority: &SourcePolicyAuthority,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        ) -> Result<CadenceSuccessor<'update>, CadenceRefusal>,
        wait: bool,
    ) -> CadenceChange {
        self.acquire_change(
            start,
            authority,
            replace,
            (
                &ke::PROCESS_WORKER,
                ke::subscribe_managed_power,
                |_: CadenceStatus| wait,
            ),
            job::SubmissionReservation::try_submit_managed,
            (
                Some(&mut ke::read_managed_clock),
                &mut CatalogueInputs::series(
                    &mut |_: usize, _: &mut ke::Config| None,
                    #[cfg(test)]
                    &ke::unmodified_receiving,
                ),
            ),
        )
    }

    /// Substitute only the controlled slot, power delivery and acquisition
    /// inputs. Keep the same issuer, reservation, publication and close.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn acquire_change_for_test<'update, Close, Subscribe>(
        &mut self,
        start: (&mut ControlledCadenceClock, Option<CadenceRequest<'_>>),
        authority: &SourcePolicyAuthority,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        ) -> Result<CadenceSuccessor<'update>, CadenceRefusal>,
        owner: (
            &'static job::WorkerSlot,
            Subscribe,
            impl FnOnce(CadenceStatus) -> bool,
        ),
        submit: impl FnMut(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        inputs: &mut CatalogueInputs<'_>,
    ) -> CadenceChange
    where
        Close: FnOnce() -> Result<(), NonZeroU32>,
        Subscribe: FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
    {
        self.acquire_change(
            start,
            authority,
            replace,
            owner,
            submit,
            #[cfg(windows)]
            (None, inputs),
            #[cfg(not(windows))]
            inputs,
        )
    }

    /// Prepare each admitted claim on one provider and monotonic chart.
    /// Retain the idle epoch through the policy edit. A new history lease
    /// cannot replace the preceding capture or lower the processing floor.
    /// Drop the worker before reporting the one actual observer retirement.
    fn acquire_change<'update, Close, Subscribe>(
        &mut self,
        start: (&mut ControlledCadenceClock, Option<CadenceRequest<'_>>),
        authority: &SourcePolicyAuthority,
        replace: impl FnOnce(
            &mut ControlledCadenceClock,
        ) -> Result<CadenceSuccessor<'update>, CadenceRefusal>,
        (slot, subscribe, installed): (
            &'static job::WorkerSlot,
            Subscribe,
            impl FnOnce(CadenceStatus) -> bool,
        ),
        mut submit: impl FnMut(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        #[cfg(windows)] (mut read_clock, inputs): (
            Option<&mut ke::ManagedClockReader<'_>>,
            &mut CatalogueInputs<'_>,
        ),
        #[cfg(not(windows))] inputs: &mut CatalogueInputs<'_>,
    ) -> CadenceChange
    where
        Close: FnOnce() -> Result<(), NonZeroU32>,
        Subscribe: FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
    {
        let chart: Arc<ProtectedPairChart> = ProtectedPairChart::start();
        let target: Arc<PowerTarget> = Arc::new(PowerTarget::new());
        let mut register: Option<Subscribe> = Some(subscribe);
        let mut floor: Option<Instant> = None;
        self.trigger_change_with(
            start,
            replace,
            (ke::EXCHANGE_TIME, installed),
            (job::ManagedWorker::new(slot), None),
            |(worker, unregister): &mut (job::ManagedWorker, Option<Close>),
             expected: &SourceConfigurationSnapshot,
             cutoff: Instant,
             previous: Option<&ManagedProtectedSeriesReport>| {
                let prefix: &[ManagedProtectedSeriesReport] =
                    previous.map_or(&[], std::slice::from_ref);
                if previous.is_some() {
                    drop(
                        target
                            .lock_after_pass()
                            .map_err(SourceProtectedProbeFailure::from_idle)?,
                    );
                }
                authority.with_protected_attempt(
                    crate::source_policy::AcquisitionTarget::Direct(expected),
                    |config: ke::Config, attempt: &mut SourceAttempt<'_>| {
                        let member: PairPreparation<'_> =
                            PairPreparation::catalogue(&chart, prefix, None, floor);
                        let job: ke::ManagedObservedJob<'_> = prepare_position(
                            inputs.configure(0, config),
                            cutoff,
                            worker,
                            &target,
                            member,
                            attempt,
                        )?;
                        if previous.is_some() {
                            ManagedProtectedCatalogueReport::check_handoff(prefix, authority)?;
                        }
                        if let Some(start) = register.take() {
                            *unregister = Some(
                                start(Arc::clone(&target))
                                    .map_err(SourceProtectedProbeFailure::from_registration)?,
                            );
                        }
                        let observed: ke::ObservedInvocation = run_member(
                            job,
                            |reservation: job::SubmissionReservation| {
                                submit(reservation, job::ProtectedRequests::History)
                            },
                            Some((attempt, job::ProtectedRequests::History)),
                            #[cfg(windows)]
                            &mut read_clock,
                            #[cfg(test)]
                            inputs.capture,
                        );
                        floor = floor.max(attempt.floor());
                        ManagedProtectedSeriesReport::from_observed(Ok(observed), attempt)
                    },
                )
            },
            |(worker, unregister): (job::ManagedWorker, Option<Close>)| {
                drop(worker);
                unregister.and_then(|close: Close| close().err())
            },
        )
    }
}

/// One immutable plan and one live admission from first reservation to
/// final collection. Renewal cannot replace the observer, monotonic chart,
/// provider, selected catalogue or absolute deadline.
struct CatalogueAcquisition<'a, Subscribe, Close> {
    /// Original authority for both selection and per-effect checks.
    authority: &'a SourcePolicyAuthority,
    /// The entire preflight roster in configuration order.
    expected: &'a [SourceConfigurationSnapshot],
    /// Shared time bounds through the final renewal.
    timing: CatalogueTiming,
    /// The one preselected comparison and numerical policy.
    request: Option<CatalogueComparison>,
    /// Admitted workload within each chart.
    passes: CataloguePasses,
    /// Monotonic invocation origin, independent of the measurement mapping.
    chart: Arc<ProtectedPairChart>,
    /// Borrow the same provider owner until the final joined take.
    worker: &'a job::ManagedWorker,
    /// The original power event recipient, including idle intervals.
    target: Arc<PowerTarget>,
    /// Transfer once on the first prepared position. Close after worker retirement.
    register: Option<Subscribe>,
    /// The captured close operation runs once after the provider leaves.
    unregister: Option<Close>,
}

impl<Subscribe, Close> CatalogueAcquisition<'_, Subscribe, Close>
where
    Subscribe: FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
{
    /// Collect one preallocated pair. A prior turn constrains preparation
    /// and policy only. Scores, mapping bindings and projections start fresh.
    /// # Errors
    /// Reject invalid capacity before acquisition. Preserve subsequent
    /// refusals in the attempted report, including an empty first pass.
    fn collect(
        &mut self,
        reports: &mut ManagedProtectedCataloguePairReport,
        preceding: Option<&ManagedProtectedCatalogueReport>,
        original: &OnceCell<(Instant, Arc<HistoryClock>)>,
        submit: &mut impl FnMut(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        #[cfg(windows)] read_clock: &mut Option<&mut ke::ManagedClockReader<'_>>,
        inputs: &mut CatalogueInputs<'_>,
    ) -> Result<(), SourceProtectedProbeFailure> {
        let mut scores: ReferenceSequence<'_> = ReferenceSequence {
            current: None,
            poll_prior: Some(1),
        };
        reports.collect(
            #[cfg(test)]
            inputs.transpose_absence,
            |report: &mut ManagedProtectedCatalogueReport,
             previous: Option<&ManagedProtectedCatalogueReport>,
             mappings: &mut [Option<CatalogueBinding>]| {
                let mut continuous: Option<&ManagedProtectedCatalogueReport> =
                    self.passes.scored_predecessor(self.request.as_ref(), previous);
                let scored_replacement: bool = continuous.is_some();
                for (position, source) in self.expected.iter().enumerate() {
                    let handoff: Option<&ManagedProtectedCatalogueReport> =
                        if position == 0 { previous.or(preceding) } else { None };
                    let member: PairPreparation<'_> = PairPreparation::catalogue(
                        &self.chart, &report.series, handoff, self.timing.floor,
                    );
                    let outcome: Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> =
                        self.authority.with_protected_attempt(
                            crate::source_policy::AcquisitionTarget::Direct(source),
                            |config: ke::Config, attempt: &mut SourceAttempt<'_>| {
                                let original: (ke::Config, Option<HistoryMappingLease>) =
                                    inputs.configure(position, config);
                                let job: ke::ManagedObservedJob<'_> = prepare_position(
                                    original,
                                    self.timing.cutoff,
                                    self.worker,
                                    &self.target,
                                    member,
                                    attempt,
                                )?;
                                if let Some(previous) = handoff {
                                    ManagedProtectedCatalogueReport::check_handoff(&previous.series, self.authority)?;
                                }
                                if let Some(start) = self.register.take() {
                                    self.unregister = Some(start(Arc::clone(&self.target))
                                        .map_err(SourceProtectedProbeFailure::from_registration)?);
                                }
                                if scored_replacement {
                                    attempt.request_scored_replacement();
                                } else if self.request.is_some() {
                                    attempt.request_working_pass();
                                }
                                let observed: ke::ObservedInvocation = run_member(
                                    job,
                                    |reservation: job::SubmissionReservation| {
                                        submit(reservation, job::ProtectedRequests::History)
                                    },
                                    Some((attempt, job::ProtectedRequests::History)),
                                    #[cfg(windows)]
                                    read_clock,
                                    #[cfg(test)]
                                    inputs.capture,
                                );
                                self.timing.floor = self.timing.floor.max(attempt.floor());
                                // Preflight and collect bind the two slice lengths.
                                ManagedProtectedSeriesReport::take_member(
                                    observed, attempt, self.authority,
                                    if self.request.is_some() { Some(&mut mappings[position]) } else { None },
                                    &mut continuous,
                                )
                            },
                        );
                    let complete: bool = report.record_member(outcome);
                    if let Some(comparison) = &self.request {
                        let supported_through: Option<MonotonicNs> = report.supported_through(continuous,scores.poll_prior);
                        if !report.check_population(
                            complete,
                            previous,
                            |members: CatalogueOriginals<'_>| -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
                                let step: Option<ReferenceStep<'_, '_>> =
                                    self.passes.step(comparison, &mut scores, original,previous,position, supported_through);
                                self.authority.observe_catalogue(
                                    members,
                                    &self.target,
                                    &mut self.timing,
                                    (comparison, step),
                                    mappings,
                                    #[cfg(test)]
                                    inputs,
                                )
                            },
                        ) {
                            break;
                        }
                    } else if !complete {
                        break;
                    }
                }
            },
        )
    }
}

impl SourcePolicyAuthority {
    /// Run one pass of three-request jobs over the complete ordered loopback catalogue.
    /// All jobs share one observer, worker, provider and exclusive absolute cutoff.
    /// Each preparation rechecks the selected source. Only three ordinary replies
    /// with an intact power observation permit another job. A missing qualified
    /// mapping leaves the packet facts available but cannot supply a comparison.
    /// # Errors
    /// Refuse invalid selection, initial authorization, preparation, registration
    /// or first worker failure. Later interruptions retain the joined prefix.
    /// No retries, plain fallback, live timing grant or clock write are performed.
    #[cfg(windows)]
    pub fn invoke_nts_protected_catalogue_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        self.invoke_single_catalogue(expected, cutoff, None)
    }

    /// Collect the entire declared loopback catalogue. Compare the first
    /// still-current position per declared operator at one common instant.
    /// A projected fit can expire before grouping. A missing timestamp
    /// requires an empty slot or expiry of all old contributors and delay
    /// donors before its first send. A verified leap conflict withholds
    /// that position even over a live fit. Mixed gaps and ambiguous warnings
    /// refuse the pass.
    /// The requested quorum stays fixed. All original revisions must remain
    /// current and every included input must survive the final check.
    /// No retry, operator-independence check, production mapping or clock effect follows.
    /// # Errors
    /// Preserve collection failures and refuse missing declarations before
    /// starting. Inspect the report for later interruption, a refused decision,
    /// complete disagreement and any independent observer cleanup error.
    #[cfg(windows)]
    pub fn invoke_nts_protected_quorum_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        self.invoke_single_catalogue(
            expected,
            cutoff,
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: None,
            }),
        )
    }

    /// Compare the first still-current position per declared operator and
    /// rank its witnesses at the same instant. Keep the same expiry and
    /// nonvoting rules as the quorum comparison. All revisions and the
    /// working inputs must survive the closing gates. No repeated vote,
    /// persistent score, production eligibility or clock correction follows.
    /// # Errors
    /// Preserve the original acquisition refusals. Inspect the returned report
    /// for later interruption, decision refusal and independent observer cleanup.
    #[cfg(windows)]
    pub fn invoke_nts_protected_principal_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        parameters: FixturePrincipalParameters,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        self.invoke_single_catalogue(
            expected,
            cutoff,
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Rank(parameters)),
            }),
        )
    }

    /// Acquire one declared laboratory catalogue, score and combine compatible
    /// representatives under the original observer, policy and mapping revisions.
    /// Apply the quorum comparison's expiry and nonvoting rules.
    /// Check aged root distance before voting and at closing for every
    /// projected position, including nonvoters and dissenters. Retain every
    /// original position and check all revisions.
    /// Request conditional displacement with
    /// [`FixtureConditionedCombinationParameters::with_operator_support`]
    /// before acquisition. Only a completed estimate can carry that result.
    /// Every working lifetime still applies. Laboratory settings establish
    /// no calibration, authority or production trust.
    /// # Errors
    /// A frequency profile requires ordered refresh and refuses before reservation.
    /// Reject preflight or acquisition failures. Inspect the returned report
    /// for per-series failures, decision refusal, disagreement and any separate
    /// observer retirement error. No staged estimate escapes a refused close.
    #[cfg(windows)]
    pub fn invoke_nts_protected_combination_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        settings: FixtureConditionedCombinationParameters,
        limit: FixtureRootDistanceLimit,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        self.invoke_single_catalogue(
            expected,
            cutoff,
            Some(CatalogueComparison::combination(
                horizon, quorum, settings, limit,
            )),
        )
    }

    /// Acquire one declared laboratory catalogue and bound the offsets
    /// supported under a fault assumption fixed before the first submission.
    /// Apply the quorum comparison's expiry and nonvoting rules.
    /// Check every original revision and enforce the distance limit on every
    /// projected source at both projection and closing.
    /// Disagreement can still yield support. Shared failures can affect more
    /// groups than assumed. This supplies no UTC, trust or clock authority.
    /// # Errors
    /// Preserve preflight and acquisition refusals. Inspect the original
    /// report for job, decision and observer failures. No staged support
    /// escapes a refused close.
    #[cfg(windows)]
    pub fn invoke_nts_protected_support_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        budget: FixtureOperatorFaultBudget,
        limit: FixtureRootDistanceLimit,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        self.invoke_single_catalogue(
            expected,
            cutoff,
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Support(budget, limit)),
            }),
        )
    }

    /// Compare one complete laboratory catalogue, then replace each position
    /// once in order. After each replacement evaluate all original positions
    /// under the same fault assumption, distance limit and exclusive cutoff.
    /// A fit expired at projection contributes no vote. At opening or on
    /// replacement, a missing timestamp needs an empty slot or complete
    /// expiry before acquisition. A verified leap conflict withholds even
    /// a live fit. This pass carries no reference scores. A returning group
    /// needs new evidence.
    /// Retain untouched positions' original ages, identities and mappings.
    /// Loss at closing refuses that comparison without reducing its population.
    /// Inspect intermediate decisions on the pair and both endpoint reports.
    /// Disagreement can still yield support. This confers no time authority.
    /// # Errors
    /// Preserve setup and acquisition failures. An interrupted job or refused
    /// comparison ends the refresh. Earlier observations remain historical.
    #[cfg(windows)]
    pub fn invoke_nts_protected_support_refresh_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        budget: FixtureOperatorFaultBudget,
        limit: FixtureRootDistanceLimit,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_windows(
            expected,
            cutoff,
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Support(budget, limit)),
            }),
            CataloguePasses::Refresh,
        )
    }

    /// Track the chosen reference across one ordered laboratory refresh.
    /// Each position supplies three authenticated receipts, then one
    /// replacement series in the same order. A missing stamp can open an
    /// empty or fully expired position but cannot replace it. A proven
    /// calendar conflict withholds that position even over a live fit.
    /// Its evidence must stay current. Only a later measured series can
    /// restore the vote. The previous history and age remain unchanged.
    /// Every comparison checks the entire roster and requires
    /// the current replacement through close. Inspect each reference update for
    /// pending, retained or newly earned results. An optional frequency
    /// profile learns once per earned reference. Check the independent
    /// admission outcome and prediction ages at projection and close.
    /// An older prediction does not renew a vote or confer clock authority.
    /// If this pass compared its first support with a settled prediction,
    /// refusal or disjoint support keeps the existing schedule.
    /// Each outgoing projection must remain within its horizon and distance
    /// ceiling until the replacement closes. A gap leaves a fresh estimate
    /// intact but rules out deferral for the rest of this acquisition.
    /// With uninterrupted full support and accepted learning, the final
    /// principal may defer its next poll to twice the initial interval from
    /// the last send, capped by the configured maximum. The new forecast
    /// must still support that instant within the original chart and input
    /// limits. Otherwise the ordinary debit stands. The single floor
    /// follows the logical source across sessions and addresses in this
    /// process. It never shortens source or endpoint restrictions.
    /// # Errors
    /// Preserve setup and acquisition failures. A refused comparison stops
    /// renewal without replacing or reviving any prior historical decision.
    #[cfg(windows)]
    pub fn invoke_nts_protected_combination_refresh_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        settings: FixtureConditionedCombinationParameters,
        limit: FixtureRootDistanceLimit,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_windows(
            expected,
            cutoff,
            Some(CatalogueComparison::combination(
                horizon, quorum, settings, limit,
            )),
            CataloguePasses::Refresh,
        )
    }

    /// Request exactly two full laboratory acquisitions under one exclusive
    /// cutoff, observer, worker and provider. A complete first pass permits
    /// another only if every original committed history or every original
    /// lacked a mapping. The first processing read of each series must
    /// follow or equal its last commit. Neither outcome grants production authority.
    /// # Errors
    /// Preserve selection, setup and first job failures. Inspect the reports
    /// for an absent second pass, an interruption and callback retirement.
    #[cfg(windows)]
    pub fn invoke_nts_protected_catalogue_pair_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_windows(expected, cutoff, None, CataloguePasses::Pair)
    }

    /// Request two guarded combinations on a single laboratory acquisition
    /// owner. Both passes use the same settings and exclusive absolute cutoff.
    /// An optional fault assumption applies to both. Each estimate includes
    /// only its own pass's observations and arithmetic.
    /// Each pass determines its own working groups from fresh evidence.
    /// A verified absence or completed disagreement can permit reacquisition.
    /// Missing timestamps preserve the old fit. Every prior input must expire
    /// before the first send to admit that absence. All current mappings must
    /// survive through close. A refused first decision ends the request.
    /// # Errors
    /// A frequency profile requires ordered refresh and refuses before reservation.
    /// Preserve failures before the first collected job. Inspect both passes
    /// for interruption, failed decisions, disagreement and shared cleanup.
    #[cfg(windows)]
    pub fn invoke_nts_protected_combination_pair_before(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        horizon: MonotonicDurationNs,
        quorum: ConfiguredQuorum,
        settings: FixtureConditionedCombinationParameters,
        limit: FixtureRootDistanceLimit,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_windows(
            expected,
            cutoff,
            Some(CatalogueComparison::combination(
                horizon, quorum, settings, limit,
            )),
            CataloguePasses::Pair,
        )
    }

    /// Preserve the original single-pass API without requesting another job.
    /// # Errors
    /// Propagate the original acquisition and retirement failures.
    #[cfg(windows)]
    fn invoke_single_catalogue(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        request: Option<CatalogueComparison>,
    ) -> Result<ManagedProtectedCatalogueReport, SourceProtectedProbeFailure> {
        Ok(self
            .invoke_catalogue_windows(expected, cutoff, request, CataloguePasses::One)?
            .first)
    }

    /// Bind the same process worker, observer and actual clock for every request.
    /// # Errors
    /// Preserve the original bounded acquisition and registration refusals.
    #[cfg(windows)]
    fn invoke_catalogue_windows(
        &self,
        expected: &[SourceConfigurationSnapshot],
        cutoff: Instant,
        request: Option<CatalogueComparison>,
        passes: CataloguePasses,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_with(
            (expected, cutoff, request, passes),
            || -> job::ManagedWorker { job::ManagedWorker::new(&ke::PROCESS_WORKER) },
            ke::subscribe_managed_power,
            job::SubmissionReservation::try_submit_managed,
            Some(&mut ke::read_managed_clock),
            &mut CatalogueInputs::series(
                // No native measurement authority until the issuer is qualified.
                &mut |_: usize, _: &mut ke::Config| None,
                #[cfg(test)]
                &ke::unmodified_receiving,
            ),
        )
    }

    /// Substitute controlled native edges only, keeping the real consumer and owner.
    /// # Errors
    /// Preserve all original selection, source, observer and retirement failures.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn invoke_catalogue_for_test<
        Owner: std::borrow::Borrow<job::ManagedWorker>,
        Close: FnOnce() -> Result<(), NonZeroU32>,
    >(
        &self,
        selection: (
            &[SourceConfigurationSnapshot],
            Instant,
            Option<CatalogueComparison>,
            CataloguePasses,
        ),
        acquire: impl FnOnce() -> Owner,
        subscribe: impl FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
        submit: impl FnMut(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        inputs: &mut CatalogueInputs<'_>,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        self.invoke_catalogue_with(
            selection,
            acquire,
            subscribe,
            submit,
            #[cfg(windows)]
            None,
            inputs,
        )
    }

    /// Register once at the first dormant reservation. Keep the owner alive until
    /// the final joined take or unconfirmed collection. Only the common epilogue
    /// closes registration after any submission. Acquire only after a valid
    /// plan. Windows owns the worker for this invocation and releases it before
    /// observer cleanup. A test can lend the same owner to a later invocation.
    /// # Errors
    /// A failure before the first report keeps any close error as a secondary fact.
    fn invoke_catalogue_with<Owner, Close, Subscribe>(
        &self,
        (expected, cutoff, request, passes): (
            &[SourceConfigurationSnapshot],
            Instant,
            Option<CatalogueComparison>,
            CataloguePasses,
        ),
        acquire: impl FnOnce() -> Owner,
        subscribe: Subscribe,
        mut submit: impl FnMut(
            job::SubmissionReservation,
            job::ProtectedRequests,
        ) -> Result<job::SubmittedJob, job::SubmitError>,
        #[cfg(windows)] mut read_clock: Option<&mut ke::ManagedClockReader<'_>>,
        inputs: &mut CatalogueInputs<'_>,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>
    where
        Owner: std::borrow::Borrow<job::ManagedWorker>,
        Close: FnOnce() -> Result<(), NonZeroU32>,
        Subscribe: FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
    {
        let reserve =
            || -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
                ManagedProtectedCataloguePairReport::prepare(
                    self,
                    expected,
                    request.as_ref(),
                    passes,
                )
            };
        let mut reports: ManagedProtectedCataloguePairReport = reserve()?;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        let mut renewals: Option<
            [(
                CatalogueContinuation<'_>,
                ManagedProtectedCataloguePairReport,
            ); 2],
        > = match inputs.continuation.take() {
            Some([next, last])
                if matches!(passes, CataloguePasses::Refresh)
                    && next.result.is_none()
                    && last.result.is_none() =>
            {
                Some([(next, reserve()?), (last, reserve()?)])
            }
            None => None,
            Some(_) => {
                return Err(SourceProtectedProbeFailure::from_source_policy(
                    SourcePolicyError::InvalidSelection,
                ));
            }
        };
        let chart: Arc<ProtectedPairChart> = ProtectedPairChart::start();
        let owner: Owner = acquire();
        let mut run: CatalogueAcquisition<'_, Subscribe, Close> = CatalogueAcquisition {
            authority: self,
            expected,
            timing: CatalogueTiming::new(cutoff),
            request,
            passes,
            chart,
            worker: owner.borrow(),
            target: Arc::new(PowerTarget::new()),
            register: Some(subscribe),
            unregister: None,
        };
        let original: OnceCell<(Instant, Arc<HistoryClock>)> = OnceCell::new();
        run.collect(
            &mut reports,
            None,
            &original,
            &mut submit,
            #[cfg(windows)]
            &mut read_clock,
            inputs,
        )?;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        let mut attempted: usize = 0;
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if let Some(steps) = &mut renewals {
            let mut previous: &ManagedProtectedCataloguePairReport = &reports;
            let mut current: OnceCell<(Instant, Arc<HistoryClock>)> = original;
            for (next, pair) in steps {
                let preceding: &ManagedProtectedCatalogueReport =
                    match next.begin(self, previous, &current, expected) {
                        Ok(Some(tail)) => tail,
                        Ok(None) => break,
                        Err(reason) => {
                            *next.result = Some(Err(reason));
                            break;
                        }
                    };
                attempted += 1;
                current = OnceCell::new();
                if let Err(failure) = run.collect(
                    pair,
                    Some(preceding),
                    &current,
                    &mut submit,
                    #[cfg(windows)]
                    &mut read_clock,
                    inputs,
                ) {
                    pair.first.interruption = Some(failure);
                }
                previous = pair;
            }
        }
        let unregister: Option<Close> = run.unregister;
        drop(owner);
        let close: Option<NonZeroU32> = unregister.and_then(|close: Close| close().err());
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if let Some(steps) = renewals {
            for (next, mut pair) in steps.into_iter().take(attempted) {
                pair.record_close(close);
                *next.result = Some(Ok(pair));
            }
        }
        reports.finish(close)
    }

    /// A shortage can skip the closing sample only after checking all
    /// original authorities. All other numerical refusals are immediate.
    /// # Errors
    /// Preserve custody failure precedence for a shortage, otherwise
    /// propagate the actual Core decision without a quorum retry.
    fn catalogue_agreement<'read, 'views, 'rows>(
        &self,
        result: Result<&'read FixtureConditionedAgreement<'views, 'rows>, FixtureConditionedError>,
        first: &ke::SourceHistory,
        target: &PowerTarget,
        members: CatalogueOriginals<'_>,
        mappings: &[Option<CatalogueBinding>],
    ) -> Result<&'read FixtureConditionedAgreement<'views, 'rows>, ProtectedHistoryError> {
        match result {
            Ok(agreement) => Ok(agreement),
            Err(
                cause @ FixtureConditionedError::Quorum(QuorumError::InsufficientWorkingGroups),
            ) => {
                // A shortage authorizes neither a closing sample nor a retry.
                let lenders: CatalogueCustodians<'_> = CatalogueCustodians {
                    authority: self,
                    target,
                    members,
                    mappings,
                    first,
                };
                let _custody: LockedCatalogue<'_, _, HistoryClockClosing<'_>> =
                    lenders.hold(HistoryClock::closing)?;
                Err(ProtectedHistoryError::Core(cause))
            }
            Err(cause) => Err(ProtectedHistoryError::Core(cause)),
        }
    }

    /// Sample the requested projection once. If every original lacks a
    /// supplied mapping, keep the complete population under custody for a
    /// second read. Do not project old fits or construct a working count.
    /// # Errors
    /// Preserve the actual timing, ownership and policy refusal. Only a
    /// complete, still-current unmapped pass can name the missing mapping.
    fn open_catalogue<'pass>(
        &self,
        target: &PowerTarget,
        timing: &mut CatalogueTiming,
        (request, step): (&CatalogueComparison, Option<&ReferenceStep<'_, '_>>),
        (members, mappings): (CatalogueOriginals<'pass>, &'pass [Option<CatalogueBinding>]),
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Result<(Instant, HistorySelection<'pass>), ProtectedHistoryError> {
        let projected: Instant = timing.sample(
            #[cfg(test)]
            (inputs, CatalogueRead::Projection),
        )?;
        let selection: HistorySelection<'pass> = request.selection(members, step, mappings)?;
        // Both the ordinary decision and the seed of a scored refresh can
        // lack every mapping. A renewal must still prove its predecessor.
        if !matches!(
            selection,
            HistorySelection::Working(..) | HistorySelection::Renewal(_, _, _, None)
        ) || mappings.len() != members.len()
            || mappings.iter().any(Option::is_some)
            || members
                .iter()
                .any(|member: &ManagedProtectedSeriesReport| -> bool { member.unmapped.is_none() })
        {
            return Ok((projected, selection));
        }
        let slots: Vec<MutexGuard<'_, ke::SourceHistory>> = self.lock_comparison(request.quorum)?;
        if members.len() != slots.len() {
            return Err(ProtectedHistoryError::Policy(
                SourcePolicyError::InvalidSelection,
            ));
        }
        for (member, slot) in members.iter().zip(&slots) {
            member.check_unmapped(slot, projected)?;
        }
        let _gates: (_, PolicyGuard<'_>) = catalogue_gates(self, target, members)?;
        let checked: Instant = timing.sample(
            #[cfg(test)]
            (inputs, CatalogueRead::Closing),
        )?;
        if checked < projected
            || members
                .iter()
                .any(|member: &ManagedProtectedSeriesReport| !member.ordered_acquisition())
        {
            return Err(ProtectedHistoryError::Core(
                FixtureConditionedError::Chronology,
            ));
        }
        Err(ProtectedHistoryError::MappingUnavailable)
    }

    /// Keep every original fit locked from provenance checks through acceptance.
    /// Closure of the last job ended its Stop scope. The pass still owns the
    /// actual observer and can reject delivery since the last job retired.
    /// # Errors
    /// Return the original comparison, custody or timing refusal. No attempt
    /// gets another admission, projection limit, deadline or observer.
    fn observe_catalogue(
        &self,
        members: CatalogueOriginals<'_>,
        target: &PowerTarget,
        timing: &mut CatalogueTiming,
        (request, mut step): (&CatalogueComparison, Option<ReferenceStep<'_, '_>>),
        mappings: &[Option<CatalogueBinding>],
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
        let (projected, selection): (Instant, HistorySelection<'_>) = self.open_catalogue(
            target,
            timing,
            (request, step.as_ref()),
            (members, mappings),
            #[cfg(test)]
            inputs,
        )?;
        self.with_compared_history(
            projected,
            request.horizon,
            request.quorum,
            selection,
            |first: &ke::SourceHistory,
             slots: &[MutexGuard<'_, ke::SourceHistory>],
             excluded: &[Option<FixturePositionRole>],
             projection: MonotonicNs,
             result: Result<&FixtureConditionedAgreement<'_, '_>, FixtureConditionedError>|
             -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
                let agreement: &FixtureConditionedAgreement<'_, '_> =
                    self.catalogue_agreement(result, first, target, members, mappings)?;
                let roles: [FixturePositionRole; MAX_POSITIONS] =
                    catalogue_roles(slots, excluded, agreement)?;
                let input_cutoff: MonotonicNs = first_input_cutoff(agreement, mappings)?;
                let (_, clock): (Instant, &Arc<HistoryClock>) = catalogue_clock(first)?;
                let prior: Option<PriorDifference<'_>> = prior_difference(clock, agreement);
                let mut staged: Option<FixturePendingReference<'_, '_>> = None;
                let invalid: ProtectedHistoryError =
                    ProtectedHistoryError::Core(FixtureConditionedError::Invariant);
                let participants: &[FixturePositionRole] =
                    roles.get(..members.len()).ok_or(invalid)?;
                let calculation: OperatorCalculation = OperatorCalculation::choose(
                    request,
                    members,
                    mappings,
                    (agreement, first),
                    participants,
                    step.as_mut(),
                    &mut staged,
                )?;
                #[cfg(test)]
                if let Some(change) = &mut inputs.before_close {
                    change(calculation.estimate(), calculation.support());
                }
                let lenders: CatalogueCustodians<'_> = CatalogueCustodians {
                    authority: self,
                    target,
                    members,
                    mappings,
                    first,
                };
                let mut custody: LockedCatalogue<'_, _, HistoryClockClosing<'_>> =
                    lenders.hold(HistoryClock::closing)?;
                let checked: Instant = timing.sample(
                    #[cfg(test)]
                    (inputs, CatalogueRead::Closing),
                )?;
                let closing: MonotonicNs = first
                    .comparison_time(checked)
                    .map_err(ProtectedHistoryError::Core)?;
                let mut report: ProtectedOperatorObservation =
                    ProtectedOperatorObservation::at_close(
                        (agreement, clock.exchange()),
                        (projected, projection),
                        (checked, closing),
                        input_cutoff,
                        roles,
                        members.len(),
                        calculation,
                    )?;
                let feedback: FixtureTerminalFeedback = ReferenceStep::close(
                    step,
                    staged,
                    agreement,
                    &mut report,
                    &lenders,
                    &mut custody.policy,
                    #[cfg(test)]
                    (inputs.after_reference, &mut custody.clock),
                )?;
                lenders.observe_correction(
                    custody,
                    &mut report,
                    (prior, feedback),
                    agreement,
                    timing,
                    #[cfg(test)]
                    inputs,
                );
                Ok(report)
            },
        )
    }
}

/// One acknowledgement from the guarded catalogue close. Never reconstruct
/// it from a historical report or another catalogue's monotonic origin.
pub(crate) struct CatalogueMovement {
    /// The entire roster was checked under this one policy allocation.
    anchor: crate::SourceIdentity,
    /// Earliest capture on the replacement chart, in the sender's domain.
    received: Instant,
    /// A single write during the independent guarded read. Moving this
    /// acknowledgement to the next chart transfers no new controller.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    handoff: std::sync::OnceLock<Instant>,
    /// Ordered immutable issuer identities and revisions. No lease or address set.
    #[cfg(test)]
    roster: [Option<(crate::SourceIdentity, std::num::NonZeroU64)>; MAX_POSITIONS],
}

impl CatalogueMovement {
    /// The acknowledgement belongs to one policy allocation throughout issuance.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(in crate::nts_ke_experiment) fn anchor(&self) -> &crate::SourceIdentity {
        &self.anchor
    }

    /// Only a successful second sample can admit a joined continuation.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    #[must_use]
    pub(in crate::nts_ke_experiment) fn handoff_at(&self) -> Option<Instant> {
        self.handoff.get().copied()
    }

    /// Require the same number, order, exact source allocations and revisions.
    /// A shared monotonic origin alone does not cover policy continuity.
    #[cfg(test)]
    pub(in crate::nts_ke_experiment) fn matches<'a>(
        &self,
        mut positions: impl Iterator<Item = &'a SourceConfigurationSnapshot>,
    ) -> bool {
        for (id, generation) in self.roster.iter().flatten() {
            let Some(current) = positions.next() else {
                return false;
            };
            if !id.same_source(current.source_identity()) || *generation != current.generation() {
                return false;
            }
        }
        positions.next().is_none()
    }
    /// Translate elapsed time against the actual guarded read exactly once.
    /// Missing, retired or unrepresentable evidence withholds re-entry but
    /// never reverses consumption. Numerical expiry can coexist with movement.
    fn confirmed(
        feedback: &FixtureTerminalFeedback,
        report: &ProtectedOperatorObservation,
        members: CatalogueOriginals<'_>,
    ) -> Option<Self> {
        let FixtureTerminalFeedback::Settled {
            observed_at,
            readiness: time_core::FixtureReferenceReadiness::CoordinateChanged,
            retirement: None,
            replacement: Some(_),
            prediction: Some(_),
            ..
        } = feedback
        else {
            return None;
        };
        let elapsed: MonotonicDurationNs = observed_at.duration_since(report.closing).ok()?;
        let received: Instant = report
            .checked
            .checked_add(std::time::Duration::from_nanos(elapsed.nanoseconds()))?;
        let anchor: &crate::SourceIdentity =
            members.iter().next()?.configuration().source_identity();
        #[cfg(test)]
        let mut originals = members.iter();
        Some(Self {
            anchor: anchor.clone(),
            received,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            handoff: std::sync::OnceLock::new(),
            #[cfg(test)]
            roster: std::array::from_fn(|_: usize| {
                let row: &SourceConfigurationSnapshot = originals.next()?.configuration();
                Some((row.source_identity().clone(), row.generation()))
            }),
        })
    }

    /// Return the original floor only to a position in the closing catalogue.
    /// The receiver must still check the individual source and mapping.
    pub(in crate::nts_ke_experiment) fn earliest(
        &self,
        source: &crate::SourceIdentity,
    ) -> Option<Instant> {
        self.anchor.same_catalogue(source).then_some(self.received)
    }
}

/// Restore the exact catalogue order without assigning a skipped position
/// the role of its next live neighbor. No position is regrouped here.
/// # Errors
/// Refuse a missing, surplus or crossed view or role before the final gates.
fn catalogue_roles(
    slots: &[MutexGuard<'_, ke::SourceHistory>],
    exclusions: &[Option<FixturePositionRole>],
    agreement: &FixtureConditionedAgreement<'_, '_>,
) -> Result<[FixturePositionRole; MAX_POSITIONS], ProtectedHistoryError> {
    let invalid: ProtectedHistoryError =
        ProtectedHistoryError::Core(FixtureConditionedError::Invariant);
    let membership: FixtureConditionedMembership = agreement.membership();
    if slots.len() != exclusions.len() || membership.roles().len() != agreement.views().len() {
        return Err(invalid);
    }
    let mut roles: [FixturePositionRole; MAX_POSITIONS] =
        [FixturePositionRole::ExpiredAtProjection; MAX_POSITIONS];
    let active: &mut [FixturePositionRole] = roles.get_mut(..slots.len()).ok_or(invalid)?;
    let mut projected = agreement.views().iter().zip(membership.roles());
    for ((slot, excluded), role) in slots.iter().zip(exclusions).zip(active) {
        if let Some(reason) = excluded {
            *role = *reason;
        } else {
            let (view, original): (&FixtureConditionedView<'_>, &FixturePositionRole) =
                projected.next().ok_or(invalid)?;
            if view.interval().label() != slot.logical_source() {
                return Err(invalid);
            }
            *role = *original;
        }
    }
    if projected.next().is_some() {
        return Err(invalid);
    }
    Ok(roles)
}

/// One timeline across joined jobs and catalogue decisions.
struct CatalogueTiming {
    /// Exclusive deadline of the original acquisition.
    cutoff: Instant,
    /// Greatest observation, including a comparison that produced no report.
    floor: Option<Instant>,
}

impl CatalogueTiming {
    /// Start once before the first reservation on the original chart.
    const fn new(cutoff: Instant) -> Self {
        Self {
            cutoff,
            floor: None,
        }
    }

    /// Retain each reading before a later check can refuse the comparison.
    /// A fresh request replaces measurements but shares the original chart.
    /// A regression preserves the greatest reading and refuses this decision.
    /// # Errors
    /// Reaching the deadline also prevents any subsequent preparation.
    fn sample(
        &mut self,
        #[cfg(test)] (inputs, edge): (&mut CatalogueInputs<'_>, CatalogueRead),
    ) -> Result<Instant, ProtectedHistoryError> {
        #[cfg(not(test))]
        let sampled: Instant = Instant::now();
        #[cfg(test)]
        let sampled: Instant = inputs.observe(edge);
        // A missing mapping can end selection before we reach the last
        // history slot. Even that refusal must follow every joined job.
        if self.floor.is_some_and(|last: Instant| sampled < last) {
            return Err(ProtectedHistoryError::Core(
                FixtureConditionedError::Chronology,
            ));
        }
        self.floor = Some(sampled);
        if sampled >= self.cutoff {
            return Err(ProtectedHistoryError::Deadline);
        }
        Ok(sampled)
    }
}

/// Bound each projected position and checked absence by all three inputs.
/// # Errors
/// Refuse an agreement with no original input instead of inventing a deadline.
fn first_input_cutoff(
    agreement: &FixtureConditionedAgreement<'_, '_>,
    bindings: &[Option<CatalogueBinding>],
) -> Result<MonotonicNs, ProtectedHistoryError> {
    agreement
        .views()
        .iter()
        .flat_map(FixtureConditionedView::contributors)
        .copied()
        .map(FixtureContributor::valid_through)
        .chain(
            bindings
                .iter()
                .flatten()
                .filter_map(CatalogueBinding::absence_through),
        )
        .min()
        .ok_or(ProtectedHistoryError::Core(
            FixtureConditionedError::Invariant,
        ))
}

impl ManagedProtectedSeriesReport {
    /// Collect the actual job before replacing its comparison binding. Check
    /// the outgoing issuer after the replacement publishes, while its original
    /// revision is still available. Any intervening withdrawal permanently
    /// vetoes the extra delay for this pass, even if all new fits succeed.
    /// # Errors
    /// Preserve collection failures without transferring an incomplete job.
    fn take_member(
        observed: ke::ObservedInvocation,
        attempt: &mut SourceAttempt<'_>,
        authority: &SourcePolicyAuthority,
        destination: Option<&mut Option<CatalogueBinding>>,
        continuous: &mut Option<&ManagedProtectedCatalogueReport>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let member: Self = Self::from_observed(Ok(observed), attempt)?;
        if let Some(binding) = destination {
            if continuous.is_some()
                && !binding
                    .as_ref()
                    .is_some_and(|prior: &CatalogueBinding| -> bool {
                        authority
                            .catalogue_policy()
                            .is_ok_and(|policy: PolicyGuard<'_>| -> bool {
                                prior.mapping().lock(&policy).is_ok()
                            })
                    })
            {
                *continuous = None;
            }
            *binding = attempt.take_binding();
        }
        Ok(member)
    }

    /// Report the saved native order through this job, including preceding
    /// jobs on the first pass when collecting a second. This historical
    /// result supplies neither a time mapping nor a vote.
    ///
    /// # Errors
    /// Preserve the first missing or contradictory capture in the prefix,
    /// including inconsistent adjustment settings at a job boundary.
    #[cfg(any(windows, all(test, target_os = "linux")))]
    pub const fn native_acquisition_order(&self) -> Result<(), ProtectedReceiptAdmission> {
        match self.catalogue_capture {
            Ok(_) => Ok(()),
            Err(reason) => Err(reason),
        }
    }

    /// Read the checked prefix ending at this job. Individual admissions
    /// cannot describe a contradiction with another job when the lease is
    /// absent. Only portable tests outside Linux omit the native model.
    const fn ordered_acquisition(&self) -> bool {
        #[cfg(any(windows, all(test, target_os = "linux")))]
        {
            self.native_acquisition_order().is_ok()
        }
        #[cfg(not(any(windows, all(test, target_os = "linux"))))]
        {
            true
        }
    }

    /// Match the untouched attempt even when a successor had no later read.
    /// # Errors
    /// Refuse a changed slot or a projection preceding the last joined observation.
    fn check_unmapped(
        &self,
        slot: &ke::SourceHistory,
        projected: Instant,
    ) -> Result<(), ProtectedHistoryError> {
        let stale: ProtectedHistoryError = ProtectedHistoryError::Policy(SourcePolicyError::Stale);
        let floor: Instant = self.greatest_receiving_read.ok_or(stale)?;
        // An older fit survives an unmapped pass. Only a newer attempt
        // supersedes these receipts, even if it observed no later time.
        if !slot.latest_attempt(&self.configuration, self.unmapped.ok_or(stale)?)
            || slot.floor() != Some(floor)
        {
            return Err(stale);
        }
        if projected < floor {
            return Err(ProtectedHistoryError::Core(
                FixtureConditionedError::Chronology,
            ));
        }
        Ok(())
    }

    /// Reconcile every original UDP peer and send epoch under the pass lock.
    /// # Errors
    /// Refuse a foreign, missing or withdrawn receipt, including a sibling's.
    pub(in crate::nts_ke_experiment) fn check_catalogue_receipts(
        &self,
        policy: &PolicyGuard<'_>,
    ) -> Result<(), SourcePolicyError> {
        for receipt in self.completed_series().ok_or(SourcePolicyError::Stale)? {
            let stamp: &ProtectedReceiptPolicy = receipt
                .history
                .receipt_policy()
                .ok_or(SourcePolicyError::Foreign)?;
            policy.check_receipt(receipt.configuration(), receipt.peer_endpoint(), stamp)?;
        }
        Ok(())
    }
}
