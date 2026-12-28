// SPDX-License-Identifier: GPL-2.0-only
//! One or two ordered laboratory acquisitions over the installed catalogue.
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
use time_domain::{MonotonicDurationNs, MonotonicNs};

use super::{
    Failed, Failure, ManagedPowerObservation, ManagedProtectedReceipt,
    ManagedProtectedSeriesReport, PairPreparation, Preceding, ProtectedPairChart, RunFailed,
    SourceAttempt, SourceConfigurationSnapshot, SourcePolicyAuthority, SourcePolicyError,
    SourceProtectedProbeFailure, job, run_member,
};
use crate::nts_ke_experiment::receiving::history::{HistoryClockClosing, HistoryMappingGuard};
use crate::nts_ke_experiment::receiving::{HistoryClock, ProtectedReceiptAdmission};
use crate::nts_ke_experiment::{self as ke, CatalogueBinding, power_target::PowerTarget};
use crate::source_policy::{
    CatalogueOriginals, HistorySelection, PolicyGuard, ProtectedReceiptPolicy,
};
use crate::{ProtectedHistoryComparison, ProtectedHistoryError};

/// Storage bound for the complete population admitted by Core's quorum check.
const MAX_POSITIONS: usize = 16;

/// The first measured slot anchors even a pass that starts with an absence.
/// # Errors
/// Reject a population without a committed clock.
fn catalogue_clock<'slot>(
    slots: &'slot [MutexGuard<'_, ke::SourceHistory>],
) -> Result<(Instant, &'slot Arc<HistoryClock>), ProtectedHistoryError> {
    slots
        .iter()
        .find_map(|slot: &MutexGuard<'_, ke::SourceHistory>| slot.reference_clock())
        .ok_or(ProtectedHistoryError::Core(FixtureConditionedError::Chart))
}

/// Retain the same evidence for a live shortage and for publication.
/// Fields drop in order on refusal, success and unwind. Power must be
/// released before the policy guard can publish release notifications.
#[must_use = "hold every original through the decision"]
struct LockedCatalogue<'pass, Power> {
    /// Reconcile any terminal operation under all the original locks.
    clock: HistoryClockClosing<'pass>,
    /// Keep each issuer locked until the decision has been accounted for.
    _held: [Option<HistoryMappingGuard<'pass>>; MAX_POSITIONS],
    /// The original observer's opaque guard.
    _power: Power,
    /// Check and charge only the policy that still owns every receipt.
    policy: PolicyGuard<'pass>,
}

/// Under the original history locks, check power, policy and every issuer
/// in catalogue order before taking the chart. Do not wait or allocate.
/// Earlier locks retire on the first refusal. No reduced population may close.
/// # Errors
/// Reject incomplete custody, contention, withdrawal or a changed revision.
fn lock_catalogue<'a>(
    authority: &'a SourcePolicyAuthority,
    target: &'a PowerTarget,
    members: CatalogueOriginals<'_>,
    mappings: &'a [Option<CatalogueBinding>],
    histories: &'a [MutexGuard<'_, ke::SourceHistory>],
) -> Result<LockedCatalogue<'a, impl Drop + 'a>, ProtectedHistoryError> {
    // Release power before policy can publish release notifications.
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
    let (_, clock): (Instant, &Arc<HistoryClock>) = catalogue_clock(histories)?;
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
            .lock()
            .map_err(|_: ProtectedReceiptAdmission| ProtectedHistoryError::MappingWithdrawn)?;
        if !original.on_clock(clock) {
            return Err(ProtectedHistoryError::MappingWithdrawn);
        }
        *slot = Some(original);
    }
    Ok(LockedCatalogue {
        clock: clock.closing()?,
        _held: held,
        _power: gates.0,
        policy: gates.1,
    })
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
    /// Remaining shared input lifetime on the original monotonic chart.
    remaining: MonotonicDurationNs,
}

impl<'pass> SupportedPoll<'pass> {
    /// Only a fully renewed, consistent comparison may defer one operation.
    /// A failed bound, expired predecessor or missing original keeps the
    /// current schedule. Never extrapolate beyond the input horizon.
    fn after_renewal(
        through: MonotonicNs,
        current: &ProtectedOperatorObservation,
        members: CatalogueOriginals<'pass>,
    ) -> Option<Self> {
        let last: usize = members.len().checked_sub(1)?;
        let model: &FixtureConditionedFrequency = current.learned(last, Some(last))?;
        let difference: time_core::FixtureForecastDifference = model.forecast_difference()?.ok()?;
        let (low, high): (i128, i128) = difference.bounds_q33();
        if current.closing > through
            || difference.prior_round().get() != 1
            || low > 0
            || high < 0
            || !(0..members.len()).all(|position: usize| -> bool {
                difference.witness(position) == Some(time_core::FixtureForecastWitness::Renewed)
            })
        {
            return None;
        }
        let original: &ManagedProtectedReceipt = members.iter().last()?.committed_terminal()?.0;
        Some(Self {
            policy: original.history.receipt_policy()?,
            sent: original.application_clock_captures()[0].monotonic_after(),
            checked: current.checked,
            remaining: current.input_cutoff.duration_since(current.closing).ok()?,
        })
    }

    /// Borrow only the original debit under the enclosing policy guard.
    pub(crate) const fn stamp(&self) -> &'pass ProtectedReceiptPolicy {
        self.policy
    }

    /// A useful future floor must strictly precede the earliest cutoff.
    pub(crate) fn permits(self, sent: Instant, due: Instant) -> bool {
        self.sent == sent
            && sent <= self.checked
            && self.checked < due
            && due.duration_since(self.checked)
                < std::time::Duration::from_nanos(self.remaining.nanoseconds())
    }
}

/// Borrow the only score owner, with the position taken from the actual
/// acquisition. Absence of a previous report identifies the initial pass.
struct ReferenceStep<'pass, 'chart> {
    /// Earlier state is consumed by preparation. A refusal ends the sequence.
    current: &'pass mut Option<FixtureCatalogueReference<'chart>>,
    /// Retain the first allocation independently of any position's replacement.
    original: &'chart OnceCell<(Instant, Arc<HistoryClock>)>,
    /// Actual new position, absent on the first complete comparison.
    replacement: Option<usize>,
    /// Last uninterrupted horizon, only for the full second pass.
    supported_through: Option<MonotonicNs>,
}

impl<'chart> ReferenceStep<'_, 'chart> {
    /// Bind the exact origin and allocation already checked across every slot
    /// by the history owner. The first position may be a declared absence.
    /// # Errors
    /// Reject an absent chart or any substitution between ordered decisions.
    fn charts<'step>(
        &self,
        slots: &'step [MutexGuard<'_, ke::SourceHistory>],
    ) -> Result<
        (
            &'chart time_core::FixtureAffineChart,
            &'step time_core::FixtureAffineChart,
        ),
        ProtectedHistoryError,
    > {
        let (origin, source): (Instant, &Arc<HistoryClock>) = catalogue_clock(slots)?;
        let original: &'chart (Instant, Arc<HistoryClock>) = self
            .original
            .get_or_init(|| -> (Instant, Arc<HistoryClock>) { (origin, Arc::clone(source)) });
        if origin != original.0 || !Arc::ptr_eq(source, &original.1) {
            return Err(ProtectedHistoryError::Core(FixtureConditionedError::Chart));
        }
        Ok((&original.1.reference, &source.reference))
    }

    /// Close the complete decision under the original power, policy and
    /// mapping guards. Continue the sole producer only through the prefix.
    /// At the final replacement close it inside Core and copy just historical
    /// evidence into the report. No callback or controller input is public.
    /// # Errors
    /// Preserve the original measured refusal before checking cutoffs that
    /// include even absent positions. Reject a missing or misplaced update.
    fn close(
        step: Option<Self>,
        staged: Option<FixturePendingReference<'_, 'chart>>,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        report: &mut ProtectedOperatorObservation,
        members: CatalogueOriginals<'_>,
        policy: &mut PolicyGuard<'_>,
        #[cfg(test)] observe: Option<&ReferenceObserver<'_>>,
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
        let (progress, pending): (Self, FixturePendingReference<'_, 'chart>) = match (step, staged)
        {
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
        // Count configured positions, including nonvoters. Core independently
        // confirms the last replacement against its immutable original roster.
        if progress
            .replacement
            .is_some_and(|index: usize| -> bool { index.checked_add(1) == Some(report.population) })
        {
            return pending
                .finish(
                    closing,
                    |terminal: FixtureTerminalReference<'_, 'chart>| -> () {
                        report.frequency = terminal.frequency().copied();
                        report.emission = terminal.emission().copied();
                        if let Some(through) = progress.supported_through
                            && let Some(poll) =
                                SupportedPoll::after_renewal(through, report, members)
                        {
                            policy.defer_supported_poll(poll);
                        }
                        #[cfg(test)]
                        if let Some(inspect) = observe {
                            inspect(report, Some(terminal));
                        }
                    },
                )
                .map(|((), feedback): ((), FixtureTerminalFeedback)| feedback)
                .map_err(refusal);
        }
        let next: FixtureCatalogueReference<'chart> = pending.close(closing).map_err(refusal)?;
        report.frequency = next.frequency().copied();
        report.emission = next.emission().copied();
        *progress.current = Some(next);
        #[cfg(test)]
        if let Some(inspect) = observe {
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

    /// Evaluate the chosen request on the original locked views once.
    /// Keep every projected position aligned, including nonvoters. Core
    /// checks each live subset against that roster and its retained cutoffs.
    /// # Errors
    /// Refuse mismatched inputs, unsupported arithmetic or lost original identity.
    fn choose<'step, 'chart>(
        request: &CatalogueComparison,
        members: CatalogueOriginals<'_>,
        mappings: &[Option<CatalogueBinding>],
        (agreement, slots): (
            &'step FixtureConditionedAgreement<'step, 'step>,
            &'step [MutexGuard<'_, ke::SourceHistory>],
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
                    ) = refresh.charts(slots)?;
                    let next: FixturePendingReference<'step, 'chart> =
                        match (refresh.current.take(), refresh.replacement) {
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

/// One declared-operator comparison sealed before retiring the pass observer.
/// Both readings are historical. This grants no live authority, independent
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
    /// Only the first successful close with nonempty support publishes a
    /// comparison. A historical refusal leaves this decision intact and
    /// consumes the same opportunity as a successful comparison.
    /// Reconcile the terminal effect before releasing the same clock guard.
    fn record_close(
        &mut self,
        mut clock: HistoryClockClosing<'_>,
        prior: Option<PriorDifference<'_>>,
        feedback: FixtureTerminalFeedback,
        members: CatalogueOriginals<'_>,
    ) {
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
        clock.record(feedback, self.closing, self.frequency(), movement);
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
        let round: u64 = match replacement {
            None => 1,
            Some(index) => u64::try_from(index).ok()?.checked_add(2)?,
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

/// The caller fixes the entire bounded workload before the first reservation.
#[derive(Clone, Copy)]
pub(in crate::nts_ke_experiment) enum CataloguePasses {
    /// Return after one attempt, as in the original catalogue API.
    One,
    /// Attempt one further acquisition only after a complete first pass.
    Pair,
    /// Check the entire population after each successive replacement.
    Refresh,
}

impl CataloguePasses {
    /// Only ordered combination carries scores from one comparison to the next.
    const fn carries_scores(self, comparison: &CatalogueComparison) -> bool {
        matches!(self, Self::Refresh)
            && matches!(comparison.choice, Some(CatalogueChoice::Combine(..)))
    }

    /// Only a scored replacement starts with an original reference. Such
    /// a pass needs a fresh fit at every position even if continuity lapses.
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
        current: &'pass mut Option<FixtureCatalogueReference<'chart>>,
        original: &'chart OnceCell<(Instant, Arc<HistoryClock>)>,
        replacement: Option<usize>,
        supported_through: Option<MonotonicNs>,
    ) -> Option<ReferenceStep<'pass, 'chart>> {
        self.carries_scores(comparison).then_some(ReferenceStep {
            current,
            original,
            replacement,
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
        if !matches!(passes, CataloguePasses::Refresh)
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
        let second: Option<ManagedProtectedCatalogueReport> = match passes {
            CataloguePasses::One => None,
            CataloguePasses::Pair => Some(ManagedProtectedCatalogueReport::reserve(
                first.population,
                quorum,
            )?),
            CataloguePasses::Refresh => {
                if !matches!(
                    request.and_then(|request: &CatalogueComparison| -> Option<CatalogueChoice> {
                        request.choice
                    }),
                    Some(CatalogueChoice::Support(_, _) | CatalogueChoice::Combine(_, _))
                ) {
                    return Err(SourceProtectedProbeFailure::from_source_policy(
                        SourcePolicyError::InvalidSelection,
                    ));
                }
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
                Some(next)
            }
        };
        Ok(Self { first, second })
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
        Ok(())
    }

    /// Preserve the first refusal and attach the single independent close result.
    /// # Errors
    /// Return the original worker or setup failure if no job was collected.
    fn finish(mut self, close: Option<NonZeroU32>) -> Result<Self, SourceProtectedProbeFailure> {
        self.first.close_error = close;
        if self.first.series.is_empty()
            && let Some(mut failure) = self.first.interruption.take()
        {
            failure.worker.cleanup.unregistration_error = close;
            return Err(failure);
        }
        if let Some(next) = &mut self.second {
            next.close_error = close;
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
    /// A delivered event between jobs prevents submitting the next reservation.
    idle_interruption: Option<ManagedPowerObservation>,
    /// Separate closing outcome. Collection and cleanup never rewrite it.
    decision: Option<Result<ProtectedOperatorObservation, ProtectedHistoryError>>,
    /// Successful checks before the final replacement, only on a refresh.
    intermediate: Option<Vec<ProtectedOperatorObservation>>,
    /// Observer close is independent of the original packet or worker result.
    close_error: Option<NonZeroU32>,
}

impl ManagedProtectedCatalogueReport {
    /// Inspect both complete acquisitions once. Require the same original
    /// definitions and negotiated peers, then carry each inclusive cutoff
    /// only as far as the very next comparison. A fresh final estimate must
    /// never hide a gap in an input it replaced.
    fn supported_through(&self, continuous: Option<&Self>) -> Option<MonotonicNs> {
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
        initial.learned(last, None)?;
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
            idle_interruption: None,
            decision: None,
            intermediate: None,
            close_error: None,
        })
    }

    /// A completed comparison may include checked absences or disagreement.
    /// Match each absence to its original binding before releasing the pass.
    /// A bare collection still requires uniform receipt admissions.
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
        &self,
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
        for member in &self.series {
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
    /// another replacement, using its closing time as a new lower bound.
    #[must_use]
    fn check_population(
        &mut self,
        complete: bool,
        previous: Option<&Self>,
        floor: &mut Option<Instant>,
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
        if let Ok(observation) = result {
            *floor = (*floor).max(Some(observation.checked_at()));
            if !terminal && let Some(intermediate) = &mut self.intermediate {
                intermediate.push(observation);
                return true;
            }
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

    /// An invalidated idle interval at activation, before the next submission.
    #[must_use]
    pub const fn idle_interruption(&self) -> Option<ManagedPowerObservation> {
        self.idle_interruption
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
    /// Each independent pass distinguishes a checked missing peer stamp from a
    /// measured history whose original inputs expired before grouping.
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

/// The two distinct observations of a requested catalogue decision.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::nts_ke_experiment) enum CatalogueRead {
    /// Before projecting any member.
    Projection,
    /// Under all original gates after projection.
    Closing,
}

/// Tests inspect a staged calculation only for the duration of this call.
#[cfg(test)]
type StagingObserver<'a> =
    dyn FnMut(Option<&FixtureConditionedCombination>, Option<&FixtureOperatorSupport>) + 'a;

/// Observe committed facts and, only on the last replacement, the single
/// scoped Core handoff. Neither the report nor a test can retain the permit.
#[cfg(test)]
pub(in crate::nts_ke_experiment) type ReferenceObserver<'a> =
    dyn Fn(&ProtectedOperatorObservation, Option<FixtureTerminalReference<'_, '_>>) + 'a;

/// Only tests may attach controlled mapping leases before preparation and
/// model native captures on the original retired receipts before transfer.
#[cfg(test)]
pub(in crate::nts_ke_experiment) struct CatalogueInputs<'a> {
    /// Supply the mapping at the source boundary, before reserving the worker.
    pub(in crate::nts_ke_experiment) prepare: &'a mut dyn FnMut(usize, &mut ke::Config),
    /// Bind native observations to the original joined allocations.
    pub(in crate::nts_ke_experiment) capture: fn(
        ke::receiving::ManagedReceivingContext,
        &job::ReceivingOutcome,
    ) -> ke::receiving::ManagedReceivingContext,
    /// A bounded script may replace the two actual readings in tests.
    pub(in crate::nts_ke_experiment) read: Option<&'a mut dyn FnMut(CatalogueRead) -> Instant>,
    /// Observe staging before a test changes authority.
    pub(in crate::nts_ke_experiment) before_close: Option<&'a mut StagingObserver<'a>>,
    /// Observe a committed score transition while the actual guards are held.
    pub(in crate::nts_ke_experiment) after_reference: Option<&'a ReferenceObserver<'a>>,
    /// Change only this retained nonvoter's receipt order after the first pass.
    pub(in crate::nts_ke_experiment) transpose_absence: Option<usize>,
}

#[cfg(test)]
impl CatalogueInputs<'_> {
    /// Sample once at the actual edge, with a scripted input only on request.
    fn observe(&mut self, edge: CatalogueRead) -> Instant {
        match &mut self.read {
            Some(read) => read(edge),
            None => Instant::now(),
        }
    }

    /// Apply the controlled preparation once, before reserving this position.
    fn configure(&mut self, index: usize, mut config: ke::Config) -> ke::Config {
        (self.prepare)(index, &mut config);
        config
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

/// Activate the next reservation only under the shared observer and chart.
/// # Errors
/// Preserve an idle power failure and drop the dormant reservation before
/// returning. No worker runs and no spent source identity is restored.
fn prepare_position<'target>(
    config: ke::Config,
    cutoff: Instant,
    worker: &job::ManagedWorker,
    target: &'target PowerTarget,
    member: PairPreparation<'_>,
    interruption: &mut Option<ManagedPowerObservation>,
) -> Result<ke::ManagedObservedJob<'target>, SourceProtectedProbeFailure> {
    let job: ke::ManagedObservedJob<'_> =
        ke::prepare_managed_observed(config, Some(cutoff), worker, target, Some(member))
            .map_err(SourceProtectedProbeFailure::from_observer_start)?;
    let idle: ManagedPowerObservation = job.active.preceding_idle();
    if idle != ManagedPowerObservation::NoEventObserved {
        *interruption = Some(idle);
        return Err(SourceProtectedProbeFailure::from_run_failure(
            RunFailed::Preparation(Failed::from(Failure::Control)),
        ));
    }
    Ok(job)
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
    /// Only original expiry at projection or a verified missing peer timestamp
    /// on an empty history can exclude a position from the working groups.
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
    /// missing-timestamp rules as the quorum comparison. All revisions and the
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
    /// Apply the quorum comparison's expiry and missing-timestamp rules.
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
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Combine(settings, limit)),
            }),
        )
    }

    /// Acquire one declared laboratory catalogue and bound the offsets
    /// supported under a fault assumption fixed before the first submission.
    /// Apply the quorum comparison's expiry and missing-timestamp rules.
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
    /// A checked missing stamp on an empty slot or a fit already expired at
    /// projection contributes no vote. A returning group needs new evidence.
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
    /// Each position supplies three authenticated receipts, then one measured
    /// replacement series in the same order. A checked missing timestamp on
    /// an empty initial position earns no credit. Its evidence must remain
    /// current until replacement. A retained fit can leave the vote only
    /// after its original cutoff at projection. Every comparison checks the entire roster and requires
    /// the current replacement through close. Inspect each reference update for
    /// pending, retained or newly earned results. An optional frequency
    /// profile learns once per earned reference. Check the independent
    /// admission outcome and prediction ages at projection and close.
    /// An older prediction does not renew a vote or confer clock authority.
    /// With uninterrupted full support and accepted learning, the final
    /// principal may defer its next poll to twice the initial interval from
    /// the last send, capped by the configured maximum. The single floor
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
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Combine(settings, limit)),
            }),
            CataloguePasses::Refresh,
        )
    }

    /// Request exactly two full laboratory acquisitions under one exclusive
    /// cutoff, observer, worker and provider. A complete first pass permits
    /// another only if every original committed history or every original
    /// lacked a mapping. Neither outcome grants production authority.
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
    /// A verified absence on an empty history or a completed disagreement
    /// can permit reacquisition. A missing timestamp cannot replace an old
    /// fit. Every original mapping must remain current through that pass's
    /// close. A refused first decision ends the request.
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
            Some(CatalogueComparison {
                quorum,
                horizon,
                choice: Some(CatalogueChoice::Combine(settings, limit)),
            }),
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
            #[cfg(test)]
            &mut CatalogueInputs {
                prepare: &mut |_: usize, _: &mut ke::Config| {},
                capture: ke::unmodified_receiving,
                read: None,
                before_close: None,
                after_reference: None,
                transpose_absence: None,
            },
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
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>
    where
        Owner: std::borrow::Borrow<job::ManagedWorker>,
        Close: FnOnce() -> Result<(), NonZeroU32>,
        Subscribe: FnOnce(Arc<PowerTarget>) -> Result<Close, ()>,
    {
        let mut reports: ManagedProtectedCataloguePairReport =
            ManagedProtectedCataloguePairReport::prepare(self, expected, request.as_ref(), passes)?;
        let chart: Arc<ProtectedPairChart> = ProtectedPairChart::start();
        let owner: Owner = acquire();
        let target: Arc<PowerTarget> = Arc::new(PowerTarget::new());
        let mut register: Option<Subscribe> = Some(subscribe);
        let mut unregister: Option<Close> = None;
        let mut history_floor: Option<Instant> = None;
        let original: OnceCell<(Instant, Arc<HistoryClock>)> = OnceCell::new();
        let mut scores: Option<FixtureCatalogueReference<'_>> = None;
        reports.collect(
            #[cfg(test)]
            inputs.transpose_absence,
            |report: &mut ManagedProtectedCatalogueReport,
             previous: Option<&ManagedProtectedCatalogueReport>,
             mappings: &mut [Option<CatalogueBinding>]| {
                let mut continuous: Option<&ManagedProtectedCatalogueReport> =
                    passes.scored_predecessor(request.as_ref(), previous);
                let allows_absence: bool = request.is_some() && continuous.is_none();
                for (position, source) in expected.iter().enumerate() {
                    let handoff: Option<&ManagedProtectedCatalogueReport> =
                        if position == 0 { previous } else { None };
                    let member: PairPreparation<'_> = PairPreparation::catalogue(
                        &chart, &report.series, handoff, history_floor,
                    );
                    let outcome: Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> =
                        self.with_protected_attempt(
                            source,
                            |config: ke::Config, attempt: &mut SourceAttempt<'_>| {
                                #[cfg(test)]
                                let config: ke::Config =
                                    inputs.configure(report.series.len(), config);
                                let job: ke::ManagedObservedJob<'_> = prepare_position(
                                    config,
                                    cutoff,
                                    owner.borrow(),
                                    &target,
                                    member,
                                    &mut report.idle_interruption,
                                )?;
                                if let Some(previous) = handoff {
                                    previous.check_handoff(self)?;
                                }
                                if let Some(start) = register.take() {
                                    unregister = Some(start(Arc::clone(&target))
                                        .map_err(SourceProtectedProbeFailure::from_registration)?);
                                }
                                if allows_absence {
                                    attempt.request_working_pass();
                                }
                                let observed: ke::ObservedInvocation = run_member(
                                    job,
                                    |reservation: job::SubmissionReservation| {
                                        submit(reservation, job::ProtectedRequests::History)
                                    },
                                    Some(attempt),
                                    #[cfg(windows)]
                                    &mut read_clock,
                                    #[cfg(test)]
                                    inputs.capture,
                                )?;
                                history_floor = history_floor.max(attempt.floor());
                                // Preflight and collect bind the two slice lengths.
                                ManagedProtectedSeriesReport::take_member(
                                    observed, attempt,
                                    if request.is_some() { Some(&mut mappings[position]) } else { None },
                                    &mut continuous,
                                )
                            },
                        );
                    let complete: bool = report.record_member(outcome);
                    if let Some(comparison) = &request {
                        let supported_through: Option<MonotonicNs> = report.supported_through(continuous);
                        if !report.check_population(
                            complete,
                            previous,
                            &mut history_floor,
                            |members: CatalogueOriginals<'_>| -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
                                let step: Option<ReferenceStep<'_, '_>> =
                                    passes.step(comparison, &mut scores, &original, previous.is_some().then_some(position), supported_through);
                                self.observe_catalogue(
                                    members,
                                    &target,
                                    cutoff,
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
        )?;
        drop(owner);
        reports.finish(unregister.and_then(|close: Close| close().err()))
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
        cutoff: Instant,
        (request, mut step): (&CatalogueComparison, Option<ReferenceStep<'_, '_>>),
        mappings: &[Option<CatalogueBinding>],
        #[cfg(test)] inputs: &mut CatalogueInputs<'_>,
    ) -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
        #[cfg(not(test))]
        let projected: Instant = Instant::now();
        #[cfg(test)]
        let projected: Instant = inputs.observe(CatalogueRead::Projection);
        if projected >= cutoff {
            return Err(ProtectedHistoryError::Deadline);
        }
        self.with_compared_history(
            projected,
            request.horizon,
            request.quorum,
            request.selection(members, step.as_ref(), mappings)?,
            |slots: &[MutexGuard<'_, ke::SourceHistory>],
             excluded: &[Option<FixturePositionRole>],
             projection: MonotonicNs,
             result: Result<&FixtureConditionedAgreement<'_, '_>, FixtureConditionedError>|
             -> Result<ProtectedOperatorObservation, ProtectedHistoryError> {
                let agreement: &FixtureConditionedAgreement<'_, '_> = match result {
                    Ok(agreement) => agreement,
                    Err(
                        cause @ FixtureConditionedError::Quorum(
                            QuorumError::InsufficientWorkingGroups,
                        ),
                    ) => {
                        // A shortage authorizes neither a closing sample nor a retry.
                        let _custody: LockedCatalogue<'_, _> =
                            lock_catalogue(self, target, members, mappings, slots)?;
                        return Err(ProtectedHistoryError::Core(cause));
                    }
                    Err(cause) => return Err(ProtectedHistoryError::Core(cause)),
                };
                let first: &ke::SourceHistory = slots.first().ok_or(
                    ProtectedHistoryError::Policy(SourcePolicyError::UnknownSource),
                )?;
                let roles: [FixturePositionRole; MAX_POSITIONS] =
                    catalogue_roles(slots, excluded, agreement)?;
                let input_cutoff: MonotonicNs = first_input_cutoff(agreement, mappings)?;
                let (_, clock): (Instant, &Arc<HistoryClock>) = catalogue_clock(slots)?;
                let prior: Option<PriorDifference<'_>> = prior_difference(clock, agreement);
                let mut staged: Option<FixturePendingReference<'_, '_>> = None;
                let calculation: OperatorCalculation = OperatorCalculation::choose(
                    request,
                    members,
                    mappings,
                    (agreement, slots),
                    roles
                        .get(..members.len())
                        .ok_or(ProtectedHistoryError::Core(
                            FixtureConditionedError::Invariant,
                        ))?,
                    step.as_mut(),
                    &mut staged,
                )?;
                #[cfg(test)]
                if let Some(change) = &mut inputs.before_close {
                    change(calculation.estimate(), calculation.support());
                }
                let mut custody: LockedCatalogue<'_, _> =
                    lock_catalogue(self, target, members, mappings, slots)?;
                #[cfg(not(test))]
                let checked: Instant = Instant::now();
                #[cfg(test)]
                let checked: Instant = inputs.observe(CatalogueRead::Closing);
                if checked >= cutoff {
                    return Err(ProtectedHistoryError::Deadline);
                }
                let closing: MonotonicNs = first
                    .comparison_time(checked)
                    .map_err(ProtectedHistoryError::Core)?;
                let mut report: ProtectedOperatorObservation = ProtectedOperatorObservation {
                    projected,
                    checked,
                    projection,
                    closing,
                    input_cutoff,
                    comparison: ProtectedHistoryComparison::from_agreement(agreement),
                    roles,
                    population: members.len(),
                    calculation,
                    settled: None,
                    frequency: None,
                    emission: None,
                };
                let feedback: FixtureTerminalFeedback = ReferenceStep::close(
                    step,
                    staged,
                    agreement,
                    &mut report,
                    members,
                    &mut custody.policy,
                    #[cfg(test)]
                    inputs.after_reference.filter(|_| custody.clock.unused()),
                )?;
                report.record_close(custody.clock, prior, feedback, members);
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
}

impl CatalogueMovement {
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
        Some(Self {
            anchor: anchor.clone(),
            received,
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
        destination: Option<&mut Option<CatalogueBinding>>,
        continuous: &mut Option<&ManagedProtectedCatalogueReport>,
    ) -> Result<Self, SourceProtectedProbeFailure> {
        let member: Self = Self::from_observed(Ok(observed), attempt)?;
        if let Some(binding) = destination {
            if continuous.is_some()
                && !binding
                    .as_ref()
                    .is_some_and(|prior: &CatalogueBinding| -> bool {
                        prior.mapping().lock().is_ok()
                    })
            {
                *continuous = None;
            }
            *binding = attempt.take_binding();
        }
        Ok(member)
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
