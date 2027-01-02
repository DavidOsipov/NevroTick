// SPDX-License-Identifier: GPL-2.0-only
//! Combination on a complete, already projected conditioned agreement.
//!
//! The original views own every numerical input except the explicit laboratory
//! settings. Keep the vote intact, classify first, then reduce in witness order.
//! An ordered refresh carries observation credit through one renewal. A guarded
//! catalogue may keep that owner for one further measurement pass. Only a
//! newly earned estimate may update the optional drift model
//! on its unchanged monotonic chart. Neither the state nor a historical result
//! authorizes a clock effect.

use std::{fmt, num::NonZeroU64};

use time_domain::{
    MonotonicDurationNs, MonotonicNs, RationalSecondsError, RationalSign, RoundedRationalSeconds,
};

use crate::{
    ArithmeticIssue, ConditionedPhaseSeconds, ConditionedRateRatio, ExactObservationRow, FitError,
    FixtureAffineChart, FixtureChartDomain, FixtureChartError, FixtureChartFrames,
    FixtureConditionedAgreement, FixtureConditionedError, FixtureConditionedMembership,
    FixtureConditionedView, FixtureContributor, FixtureEnclosureError, FixtureFrequencyAdmission,
    FixtureFrequencyError, FixtureFrequencyNumericError, FixtureFrequencyProfile, FixtureInterval,
    FixtureOperatorFaultBudget, FixtureOperatorSupport, FixturePositionRole, FixturePrincipalError,
    FixturePrincipalOutcomeKind, FixturePrincipalParameters, FixturePrincipalState,
    FixturePrincipalStratum, FixtureProjectionError, FixtureRateSettlementCompletion,
    FixtureRootDistanceLimit, FixtureSeriesDeclaration, FixtureTrackingProjectionError,
    FixtureWitness,
    conditioned_fit::history::agreement::{OriginalSeries, ProjectionWindow},
    conditioned_window::PHASE_DENOMINATOR,
    principal::{ConditionedEvent, ConditionedRank},
    projection_enclosure::enclose_labeled_scalars,
    regression::{FrequencyAnchor, FrequencyPrediction, FrequencyPrior, admit_tracking_skew},
};

use super::{
    FixtureCombinationError, FixtureCombinationLifecycleStep, FixtureCombinationParameters,
    FixtureCombinationSourceStatus as Status, FixtureCombinationStep, MAX_SUPPORTERS, Quantities,
    RawUncertainty, SupporterValues,
    chart::{ChartQuantities, ChartReductionError, ChartSums, Companion, CompanionError},
    lifecycle::{CompatibilityFailure, distance_limit, rate_exclusion},
};

/// One fixed decision policy. The common tracking skew is a caller assertion
/// in seconds per second, independent of each interval's growth and each fit.
#[derive(Clone, Copy)]
pub struct FixtureConditionedCombinationParameters {
    /// Original scoring policy, fixed across an ordered refresh.
    principal: FixturePrincipalParameters,
    /// Checked inclusion thresholds, without penalties from any other pass.
    combination: FixtureCombinationParameters,
    /// One admitted laboratory assertion for all representatives.
    skew: f64,
    /// Optional assumption over every original representative, including dissent.
    budget: Option<FixtureOperatorFaultBudget>,
    /// Fixed before the first comparison. Never activated on a standalone pass.
    frequency: Option<FixtureFrequencyProfile>,
}

impl fmt::Debug for FixtureConditionedCombinationParameters {
    /// Omit supplied settings.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedCombinationParameters { .. }")
    }
}

impl FixtureConditionedCombinationParameters {
    /// Bind the settings before selection. Either zero sign is admitted here.
    /// A reached reciprocal still requires a strictly positive divisor.
    /// # Errors
    /// Reject unsupported or negative skew with no stored or default value.
    pub fn new(
        principal: FixturePrincipalParameters,
        combination: FixtureCombinationParameters,
        common_tracking_skew_seconds_per_second: f64,
    ) -> Result<Self, FixtureTrackingProjectionError> {
        Ok(Self {
            principal,
            combination,
            skew: admit_tracking_skew(common_tracking_skew_seconds_per_second)?,
            budget: None,
            frequency: None,
        })
    }

    /// Request displacement about the combined phase. Fix the assumption for
    /// the entire observation window before acquisition. Each comparison
    /// requires declared operators on all live views and a distance ceiling.
    /// Its working population must still support the chosen fault budget.
    #[must_use]
    pub const fn with_operator_support(self, budget: FixtureOperatorFaultBudget) -> Self {
        Self {
            budget: Some(budget),
            ..self
        }
    }

    /// Request drift estimation for a single ordered refresh in one unchanged
    /// monotonic chart. Standalone combination cannot consume this profile.
    #[must_use]
    pub const fn with_frequency_profile(self, profile: FixtureFrequencyProfile) -> Self {
        Self {
            frequency: Some(profile),
            ..self
        }
    }

    /// Let an acquisition owner refuse unsupported modes before any reservation.
    #[must_use]
    pub const fn frequency_requested(&self) -> bool {
        self.frequency.is_some()
    }
}

/// A failed estimate or renewal. No partial contributor set or quantities escape.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum FixtureConditionedCombinationError {
    /// The complete agreement could not supply the requested offset hypotheses.
    Support(FixtureConditionedError),
    /// Missing historical support or a different assumption or hull at publication.
    IncompatibleSupport,
    /// The combined phase and its error did not fit the signed Q33 lattice.
    Displacement(FixtureEnclosureError),
    /// The actual scoring or original projected distance failed.
    Principal(FixturePrincipalError),
    /// Catalogue positions do not match the expected live subset or a
    /// refresh changed its configured quorum or ceiling.
    Catalogue,
    /// A position is missing its declared group or complete three-row input.
    Series {
        /// Bounded original catalogue position.
        index: usize,
    },
    /// A position outside the current renewal changed its original inputs.
    Changed {
        /// Bounded original catalogue position.
        index: usize,
    },
    /// The next association failed its identity, timing or chart checks.
    Renewal {
        /// Bounded original catalogue position.
        index: usize,
    },
    /// Every position has already been replaced in this pass.
    Complete,
    /// A caller requested the ordered drift model on a standalone comparison.
    FrequencyRequiresRefresh,
    /// A model needed by the comparison lost support before closing.
    Frequency(FixtureFrequencyError),
    /// A member of the original comparison failed its final time check.
    Closing(FixtureConditionedError),
    /// The original reference receiver refused the ordered selection.
    Reference(crate::FixtureReferenceInputError),
    /// One reached comparison primitive was unsupported.
    Compatibility {
        /// Original compatibility operation.
        step: FixtureCombinationLifecycleStep,
        /// Checked arithmetic cause.
        source: FitError,
    },
    /// The exact newest phase could not be represented with its bound.
    Anchor(RationalSecondsError),
    /// The fitted correction is outside the combination domain before addition.
    PhaseCorrection {
        /// Original point restriction, without retaining the fitted value.
        issue: ArithmeticIssue,
    },
    /// The checked point kernel rejected a reached operation or scalar.
    Reduction(FixtureCombinationError),
    /// An outward deterministic error calculation failed.
    Bound(FixtureChartError),
    /// A reciprocal lacked a proved positive margin.
    UnprovedPositiveMargin,
    /// A private view, role, index or checked result disagreed with its owner.
    Invariant,
}

use FixtureConditionedCombinationError as Failure;

impl fmt::Debug for Failure {
    /// Expose only a fixed refusal family.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, out)
    }
}

impl fmt::Display for Failure {
    /// Keep supplied values, context and population out of diagnostics.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Support(_) => "conditioned operator support refused",
            Self::IncompatibleSupport => "conditioned support comparison unavailable",
            Self::Displacement(_) => "conditioned displacement refused",
            Self::Principal(_) => "conditioned combination principal refused",
            Self::Catalogue => "conditioned catalogue population refused",
            Self::Series { .. } => "conditioned refresh series refused",
            Self::Changed { .. } => "conditioned retained series changed",
            Self::Renewal { .. } => "conditioned replacement refused",
            Self::Complete => "conditioned refresh exhausted",
            Self::FrequencyRequiresRefresh => "conditioned frequency requires ordered refresh",
            Self::Frequency(_) => "conditioned frequency support refused",
            Self::Closing(_) => "conditioned closing observation refused",
            Self::Reference(_) => "conditioned reference input refused",
            Self::Compatibility { .. } => "conditioned compatibility arithmetic refused",
            Self::Anchor(_) => "conditioned phase conversion refused",
            Self::PhaseCorrection { .. } => "conditioned phase input refused",
            Self::Reduction(_) => "conditioned reduction refused",
            Self::Bound(_) => "conditioned combination bound refused",
            Self::UnprovedPositiveMargin => "conditioned divisor margin unproved",
            Self::Invariant => "conditioned combination invariant failed",
        })
    }
}

impl std::error::Error for Failure {
    /// Borrow only checked causes with bounded diagnostics.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Support(source) | Self::Closing(source) => Some(source),
            Self::Displacement(source) => Some(source),
            Self::Principal(source) => Some(source),
            Self::Frequency(source) => Some(source),
            Self::Reference(source) => Some(source),
            Self::Compatibility { source, .. } => Some(source),
            Self::Anchor(source) => Some(source),
            Self::Reduction(source) => Some(source),
            Self::Bound(source) => Some(source),
            Self::PhaseCorrection { .. }
            | Self::UnprovedPositiveMargin
            | Self::Invariant
            | Self::Catalogue
            | Self::IncompatibleSupport
            | Self::Series { .. }
            | Self::Changed { .. }
            | Self::Renewal { .. }
            | Self::FrequencyRequiresRefresh
            | Self::Complete => None,
        }
    }
}

impl From<ChartReductionError> for Failure {
    /// Preserve checked point and companion failures in original operation order.
    fn from(error: ChartReductionError) -> Self {
        match error {
            ChartReductionError::Combination(source)
            | ChartReductionError::Companion(CompanionError::Value { source }) => {
                Self::Reduction(source)
            }
            ChartReductionError::Companion(CompanionError::Bound { source }) => Self::Bound(source),
            ChartReductionError::Companion(CompanionError::UnprovedPositiveMargin) => {
                Self::UnprovedPositiveMargin
            }
            ChartReductionError::Invariant
            | ChartReductionError::Companion(
                CompanionError::InvalidPoint { .. }
                | CompanionError::InvalidError
                | CompanionError::ValidationInvariant,
            ) => Self::Invariant,
        }
    }
}

impl From<CompatibilityFailure> for Failure {
    /// Preserve the original primitive and role without accepting lifecycle faults.
    fn from(CompatibilityFailure { step, source }: CompatibilityFailure) -> Self {
        Self::Compatibility { step, source }
    }
}

/// A conditional distance is meaningful only for this estimate's original
/// support. An empty feasible set has no distance, even with a valid estimate.
#[derive(Clone, Copy, Eq, PartialEq)]
struct Displacement {
    /// Original complete population and assumption.
    support: FixtureOperatorSupport,
    /// Unsigned Q33 ticks. The span between two i64 ticks fits in u64.
    maximum_q33: Option<u64>,
}

impl Displacement {
    /// Enclose the represented phase plus and minus its arithmetic error
    /// without first rounding either sum. The label carries only the original
    /// principal's identity into the private scalar conversion. For phase in
    /// [a, b] and offset in [L, U], differences lie in [a − U, b − L].
    /// # Errors
    /// Refuse out-of-range endpoints without clipping or publishing a distance.
    fn new(
        support: FixtureOperatorSupport,
        principal: &FixtureConditionedView<'_>,
        quantities: &ChartQuantities,
    ) -> Result<Self, Failure> {
        let maximum_q33: Option<u64> = match support.bounds_q33() {
            None => None,
            Some((low, high)) => {
                let phase: FixtureInterval = enclose_labeled_scalars(
                    principal.interval().label().get(),
                    quantities.points.phase_seconds,
                    quantities.phase_error,
                )
                .map_err(Failure::Displacement)?
                .0;
                Some(
                    phase
                        .lower()
                        .abs_diff(high)
                        .max(phase.upper().abs_diff(low)),
                )
            }
        };
        Ok(Self {
            support,
            maximum_q33,
        })
    }
}

/// Fitted estimate at this comparison's common instant. Positions have
/// meaning only in the original catalogue. The two absolute bounds account
/// for fit point error and arithmetic at the supplied binary64 weights.
/// They do not include weight uncertainty, physical error or source trust.
#[derive(Clone, Copy)]
#[must_use = "inspect the historical contributors and both arithmetic bounds"]
pub struct FixtureConditionedCombination {
    /// Original roster position, independent of ascending reduction order.
    principal: usize,
    /// One status per original position, including nonvoters.
    statuses: [Status; MAX_SUPPORTERS],
    /// Original population before grouping and exclusion.
    population: usize,
    /// Checked scalar and error results of one complete reduction.
    quantities: ChartQuantities,
    /// Requested conditional evidence from this same agreement only.
    displacement: Option<Displacement>,
}

impl fmt::Debug for FixtureConditionedCombination {
    /// Omit numerical results and membership.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedCombination { .. }")
    }
}

impl PartialEq for FixtureConditionedCombination {
    /// Exact historical equality, including each supplied or computed zero sign.
    fn eq(&self, other: &Self) -> bool {
        let Self {
            principal,
            statuses,
            population,
            quantities,
            displacement,
        } = self;
        *principal == other.principal
            && *population == other.population
            && *statuses == other.statuses
            && *displacement == other.displacement
            && bits(quantities) == bits(&other.quantities)
    }
}

impl Eq for FixtureConditionedCombination {}

/// Exhaustively retain every numerical bit for historical comparisons.
fn bits(value: &ChartQuantities) -> [u64; 7] {
    let ChartQuantities {
        points:
            Quantities {
                phase_seconds,
                phase_rate_seconds_per_second,
                phase_standard_deviation_seconds,
                rate_standard_deviation_seconds_per_second,
                tracking_skew_seconds_per_second,
            },
        phase_error,
        rate_error,
    } = value;
    [
        phase_seconds,
        phase_rate_seconds_per_second,
        phase_standard_deviation_seconds,
        rate_standard_deviation_seconds_per_second,
        tracking_skew_seconds_per_second,
        phase_error,
        rate_error,
    ]
    .map(|v: &f64| -> u64 { v.to_bits() })
}

impl FixtureConditionedCombination {
    /// Scatter the live contributions and chosen position back into an
    /// independently checked catalogue order. Missing positions supplied
    /// no value. Change the estimate only after all destinations exist.
    /// # Errors
    /// Reject mismatched widths or positions outside the original roster.
    fn restore_positions(&mut self, order: &[usize], population: usize) -> Result<(), Failure> {
        if order.len() != self.statuses().len() {
            return Err(Failure::Invariant);
        }
        let mut statuses: [Status; MAX_SUPPORTERS] = [Status::OutsideWitness; MAX_SUPPORTERS];
        let active: &mut [Status] = statuses.get_mut(..population).ok_or(Failure::Invariant)?;
        for (&index, &status) in order.iter().zip(self.statuses()) {
            *active.get_mut(index).ok_or(Failure::Invariant)? = status;
        }
        self.principal = *order.get(self.principal).ok_or(Failure::Invariant)?;
        self.statuses = statuses;
        self.population = population;
        Ok(())
    }

    /// Conditional support at projection, including dissenting groups.
    /// `None` means unrequested. Requested support can itself be empty.
    #[must_use]
    pub const fn operator_support(&self) -> Option<FixtureOperatorSupport> {
        match self.displacement {
            Some(value) => Some(value.support),
            None => None,
        }
    }

    /// Outward maximum distance in Q33 ticks from the fitted phase, including
    /// its arithmetic error at represented weights, to the entire support.
    /// Absent for empty or unrequested support. This establishes neither
    /// physical UTC accuracy nor a bound on an uncorrected local clock.
    #[must_use]
    pub const fn maximum_displacement_q33(&self) -> Option<u64> {
        match self.displacement {
            Some(value) => value.maximum_q33,
            None => None,
        }
    }

    /// Index in the status slice, including siblings and dissenters. Catalogue
    /// and refresh estimates also count expired positions. A standalone
    /// estimate without a catalogue uses view order.
    #[must_use]
    pub const fn principal_position(&self) -> usize {
        self.principal
    }

    /// Every original position, in order. Only Principal and Contributor
    /// participated in the estimate. No position changes the original quorum.
    #[must_use]
    pub fn statuses(&self) -> &[Status] {
        &self.statuses[..self.population]
    }

    /// Positive means the local clock is behind, in seconds.
    #[must_use]
    pub const fn phase_seconds(&self) -> f64 {
        self.quantities.points.phase_seconds
    }

    /// Absolute deterministic phase error in seconds at represented weights.
    #[must_use]
    pub const fn phase_roundoff_seconds(&self) -> f64 {
        self.quantities.phase_error
    }

    /// Combined signed fitted rate, in seconds per second.
    #[must_use]
    pub const fn phase_rate_seconds_per_second(&self) -> f64 {
        self.quantities.points.phase_rate_seconds_per_second
    }

    /// Absolute deterministic rate error in seconds per second at represented weights.
    #[must_use]
    pub const fn rate_roundoff_seconds_per_second(&self) -> f64 {
        self.quantities.rate_error
    }

    /// Projected statistical phase deviation around the chosen principal.
    #[must_use]
    pub const fn phase_standard_deviation_seconds(&self) -> f64 {
        self.quantities.points.phase_standard_deviation_seconds
    }

    /// Combined statistical rate deviation in seconds per second.
    #[must_use]
    pub const fn rate_standard_deviation_seconds_per_second(&self) -> f64 {
        self.quantities
            .points
            .rate_standard_deviation_seconds_per_second
    }

    /// Combined tracking skew assertion, separate from the statistical rates.
    #[must_use]
    pub const fn tracking_skew_seconds_per_second(&self) -> f64 {
        self.quantities.points.tracking_skew_seconds_per_second
    }
}

/// Project the same aged distance used for principal scoring, in seconds.
/// # Errors
/// Preserve failure of the original distance arithmetic.
fn distance(view: &FixtureConditionedView<'_>) -> Result<f64, Failure> {
    let (_, value): (f64, f64) = view
        .terms()
        .aged_distance(view.fit().elapsed().seconds())
        .map_err(|source: FixtureProjectionError| -> Failure {
            Failure::Principal(FixturePrincipalError::Projection { source })
        })?;
    Ok(value)
}

/// Recover the absolute fitted phase from the original newest exact numerator
/// and its projected correction. Never use the interval center as a fitted value.
/// # Errors
/// Retain the conversion, addition or outward bound failure before weighting.
fn phase(view: &FixtureConditionedView<'_>) -> Result<Companion, Failure> {
    let numerator: i128 = view.fit().newest_row().corrected_phase_numerator();
    let anchor: RoundedRationalSeconds = RoundedRationalSeconds::new(
        if numerator < 0 {
            RationalSign::Negative
        } else {
            RationalSign::Positive
        },
        numerator.unsigned_abs(),
        NonZeroU64::new(PHASE_DENOMINATOR).ok_or(Failure::Invariant)?,
    )
    .map_err(Failure::Anchor)?;
    let correction: ConditionedPhaseSeconds = view.fit().phase_correction_seconds();
    let base: Companion = Companion::new(anchor.seconds(), anchor.absolute_roundoff_seconds())
        .map_err(ChartReductionError::Companion)?;
    // A conditioned fit can retain a subnormal correction. Distinguish
    // rejection of that input from a failure of the subsequent addition.
    let change: Companion = Companion::new(correction.value(), correction.absolute_error())
        .map_err(|error: CompanionError| -> Failure {
            match error {
                CompanionError::InvalidPoint { issue } => Failure::PhaseCorrection { issue },
                other => Failure::from(ChartReductionError::Companion(other)),
            }
        })?;
    Ok(base
        .add(change, FixtureCombinationStep::ConditionedPhase)
        .map_err(ChartReductionError::Companion)?)
}

/// Classify the complete original witness before taking any reciprocals. The
/// fixed prefix carries roster positions and distances in witness label order.
struct Classified {
    /// Witness ordinal to original position and aged root distance in seconds.
    witness: [(usize, f64); MAX_SUPPORTERS],
    /// Number of populated witness entries, before compatibility filtering.
    count: usize,
    /// Original position of the actual principal.
    principal: usize,
    /// All roles, including nonwitness positions.
    statuses: [Status; MAX_SUPPORTERS],
}

impl Classified {
    /// Bind every original witnessed representative and test distance before rate.
    /// # Errors
    /// Refuse incomplete membership or the first unsupported compatibility step.
    fn new(
        agreement: &FixtureConditionedAgreement<'_, '_>,
        chosen: &FixtureConditionedView<'_>,
        settings: FixtureConditionedCombinationParameters,
    ) -> Result<Self, Failure> {
        let views: &[FixtureConditionedView<'_>] = agreement.views();
        let membership: FixtureConditionedMembership = agreement.membership();
        let witness: &FixtureWitness = agreement
            .selection()
            .witnessed()
            .ok_or(Failure::Invariant)?;
        let count: usize = witness.supporters().len();
        if !(2..=MAX_SUPPORTERS).contains(&count)
            || membership.roles().len() != views.len()
            || views.len() > MAX_SUPPORTERS
        {
            return Err(Failure::Invariant);
        }
        let limit: f64 =
            distance_limit(distance(chosen)?, settings.principal, settings.combination)?;
        let mut entries: [(usize, f64); MAX_SUPPORTERS] = [(0, 0.0); MAX_SUPPORTERS];
        let mut statuses: [Status; MAX_SUPPORTERS] = [Status::OutsideWitness; MAX_SUPPORTERS];
        let mut principal: Option<usize> = None;
        for (entry, label) in entries.iter_mut().zip(witness.supporters()) {
            let (index, view): (usize, &FixtureConditionedView<'_>) = views
                .iter()
                .enumerate()
                .find(|(_, view): &(usize, &FixtureConditionedView<'_>)| -> bool {
                    view.interval().label() == label
                })
                .ok_or(Failure::Invariant)?;
            let status: &mut Status = statuses.get_mut(index).ok_or(Failure::Invariant)?;
            if membership.roles().get(index) != Some(&FixturePositionRole::OuterSupporter)
                || *status != Status::OutsideWitness
            {
                return Err(Failure::Invariant);
            }
            let root: f64 = distance(view)?;
            *entry = (index, root);
            *status = if std::ptr::eq(chosen, view) {
                principal = Some(index);
                Status::Principal
            } else if root > limit {
                Status::DistanceExcluded
            } else {
                rate_exclusion(
                    chosen.fit().report().frequency_ratio().value(),
                    view.fit().report().frequency_ratio().value(),
                    settings.skew,
                    settings.skew,
                    settings.combination,
                )?
                .unwrap_or(Status::Contributor)
            };
        }
        Ok(Self {
            witness: entries,
            count,
            principal: principal.ok_or(Failure::Invariant)?,
            statuses,
        })
    }

    /// Reduce just compatible representatives in ascending label order. Even a
    /// single remaining contributor must pass every multisource divisor check.
    /// # Errors
    /// Reject the first reached numerical failure or private slot disagreement.
    fn reduce(
        self,
        views: &[FixtureConditionedView<'_>],
        skew: f64,
        support: Option<FixtureOperatorSupport>,
    ) -> Result<FixtureConditionedCombination, Failure> {
        let chosen: &FixtureConditionedView<'_> =
            views.get(self.principal).ok_or(Failure::Invariant)?;
        let principal: Companion = phase(chosen)?;
        let mut sums: ChartSums = ChartSums::empty()?;
        for (ordinal, &(index, distance)) in self.witness.iter().take(self.count).enumerate() {
            let view: &FixtureConditionedView<'_> = views.get(index).ok_or(Failure::Invariant)?;
            let point: Companion = match self.statuses.get(index) {
                Some(Status::Principal) => principal,
                Some(Status::Contributor) => phase(view)?,
                Some(Status::DistanceExcluded | Status::RateExcluded) => continue,
                _ => return Err(Failure::Invariant),
            };
            let rate: ConditionedRateRatio = view.fit().report().frequency_ratio();
            let values: SupporterValues = SupporterValues {
                distance,
                phase: point.value(),
                rate: rate.value(),
                phase_sd: view.fit().phase_standard_error().value(),
                rate_sd: view.fit().report().rate_standard_error().value(),
                tracking_skew: skew,
            };
            sums = sums.with_values(
                values,
                point.error(),
                rate.absolute_error(),
                principal.value(),
                ordinal,
            )?;
        }
        let quantities: ChartQuantities = sums.finish()?;
        let statistics: RawUncertainty = RawUncertainty {
            phase_standard_deviation_seconds: quantities.points.phase_standard_deviation_seconds,
            rate_standard_deviation_seconds_per_second: quantities
                .points
                .rate_standard_deviation_seconds_per_second,
            tracking_skew_seconds_per_second: quantities.points.tracking_skew_seconds_per_second,
        };
        statistics.check().map_err(Failure::Reduction)?;
        let displacement: Option<Displacement> = match support {
            Some(original) => Some(Displacement::new(original, chosen, &quantities)?),
            None => None,
        };
        Ok(FixtureConditionedCombination {
            principal: self.principal,
            statuses: self.statuses,
            population: views.len(),
            quantities,
            displacement,
        })
    }
}

impl FixtureConditionedAgreement<'_, '_> {
    /// Choose the initial principal once and combine its compatible supporters.
    ///
    /// Supply strata for the complete original catalogue. If requested, check
    /// support before ranking, independent of the winning witness and exclusions.
    /// A nonempty support cannot resolve disagreement. No guaranteed common
    /// tick over the whole witness yields no estimate. This historical result
    /// cannot refresh a source or authorize a write. The caller owns the final
    /// validity check on every original position, including noncontributors.
    /// # Errors
    /// Refuse a refresh-only frequency profile before scoring. Propagate
    /// missing or mismatched metadata and unsupported arithmetic.
    /// All work is local to at most sixteen original positions. No partial
    /// classification, principal or reduction escapes on refusal.
    pub fn initial_combination(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
    ) -> Result<Option<FixtureConditionedCombination>, FixtureConditionedCombinationError> {
        if settings.frequency_requested() {
            return Err(Failure::FrequencyRequiresRefresh);
        }
        let (_, observation): (FixturePrincipalState, FixtureReferenceUpdate) =
            self.rank_and_combine(settings, strata, ConditionedEvent::Seed(settings.principal))?;
        Ok(observation.estimate)
    }

    /// Combine the already compared live views of a one-based catalogue.
    ///
    /// `roles` covers the original positions. Each view must have the label
    /// of its original position (one plus its index) and its original role.
    /// Only positions marked [`FixturePositionRole::ExpiredAtProjection`] or
    /// [`FixturePositionRole::Unmeasured`] can be absent. Supply one stratum per
    /// live view, in order. The caller checks each exclusion and final guard.
    /// This operation cannot remove a view or recompute agreement.
    ///
    /// Returned statuses and the principal index address the full catalogue.
    /// Every absent position is outside the witness and contributes no value.
    /// # Errors
    /// Reject inconsistent layout even without a common tick. Propagate
    /// [`Self::initial_combination`] failures without publishing a partial result.
    pub fn initial_catalogue_combination(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
        roles: &[FixturePositionRole],
    ) -> Result<Option<FixtureConditionedCombination>, FixtureConditionedCombinationError> {
        let membership: FixtureConditionedMembership = self.membership();
        let views: &[FixtureConditionedView<'_>] = self.views();
        if roles.len() > MAX_SUPPORTERS || membership.roles().len() != views.len() {
            return Err(Failure::Catalogue);
        }
        if strata.len() != views.len() {
            return Err(Failure::Principal(
                FixturePrincipalError::MetadataCountMismatch,
            ));
        }
        let mut positions: [usize; MAX_SUPPORTERS] = [0; MAX_SUPPORTERS];
        let mut live =
            roles
                .iter()
                .enumerate()
                .filter(|(_, role): &(usize, &FixturePositionRole)| {
                    !matches!(
                        role,
                        FixturePositionRole::ExpiredAtProjection | FixturePositionRole::Unmeasured
                    )
                });
        let order: &mut [usize] = positions.get_mut(..views.len()).ok_or(Failure::Invariant)?;
        for ((slot, stratum), (view, actual)) in order
            .iter_mut()
            .zip(strata)
            .zip(views.iter().zip(membership.roles()))
        {
            let (index, supplied): (usize, &FixturePositionRole) =
                live.next().ok_or(Failure::Catalogue)?;
            let label: usize =
                usize::try_from(view.interval().label().get()).map_err(|_| Failure::Catalogue)?;
            if label.checked_sub(1) != Some(index)
                || actual != supplied
                || stratum.source_id() != view.interval().label()
            {
                return Err(Failure::Catalogue);
            }
            *slot = index;
        }
        if live.next().is_some() {
            return Err(Failure::Catalogue);
        }
        let Some(mut estimate): Option<FixtureConditionedCombination> =
            self.initial_combination(settings, strata)?
        else {
            return Ok(None);
        };
        estimate.restore_positions(order, roles.len())?;
        Ok(Some(estimate))
    }

    /// Stage exactly one ranking and reduce only a newly earned reference.
    /// # Errors
    /// Preserve the original support, selection and reduction failures.
    fn rank_and_combine(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
        event: ConditionedEvent<'_>,
    ) -> Result<(FixturePrincipalState, FixtureReferenceUpdate), Failure> {
        let support: Option<FixtureOperatorSupport> = match settings.budget {
            Some(budget) => Some(self.operator_support(budget).map_err(Failure::Support)?),
            None => None,
        };
        let rank: ConditionedRank = self
            .rank_conditioned(event, strata)
            .map_err(Failure::Principal)?;
        let estimate: Option<FixtureConditionedCombination> = if rank.kind.reference_ready() {
            let position: usize = rank.position.ok_or(Failure::Invariant)?;
            let chosen: &FixtureConditionedView<'_> =
                self.views().get(position).ok_or(Failure::Invariant)?;
            let result: FixtureConditionedCombination = Classified::new(self, chosen, settings)?
                .reduce(self.views(), settings.skew, support)?;
            if result.principal_position() != position {
                return Err(Failure::Invariant);
            }
            Some(result)
        } else {
            None
        };
        Ok((
            rank.state,
            FixtureReferenceUpdate {
                kind: rank.kind,
                // Only the serial owner can name the stepped catalogue
                // position. Its live view may have just been withheld.
                updated: None,
                principal: rank.position,
                estimate,
            },
        ))
    }

    /// Start one ordered laboratory refresh on the complete comparison.
    ///
    /// Bind the full declared three-row inputs, original ceiling, quorum and
    /// ranking policy for at most sixteen individual replacements. All initial
    /// observations arrive together. A missing guaranteed witness still starts
    /// the sequence. The caller must check original ownership and closing time
    /// before retaining the result of each step, including this one. With
    /// a frequency profile, keep the monotonic chart unchanged and also
    /// call [`FixtureConditionedRefresh::frequency_at_close`] or its
    /// check-only counterpart using that same closing observation.
    /// Inspect model admission separately.
    /// # Errors
    /// Refuse missing declarations, incompatible histories or a failed initial
    /// computation. No observation, score or pending credit escapes on error.
    pub fn begin_refresh(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
    ) -> Result<FixtureConditionedRefresh, FixtureConditionedCombinationError> {
        self.seed_refresh(settings, strata, None)
    }

    /// Start the same ordered refresh on a one-based catalogue with checked
    /// absences. Supply one entry per original position. A measured position
    /// has no separate declaration and must supply its live view. An absent
    /// position supplies only its declaration, with the first view's chart
    /// and horizon. Only a later series on that position can earn it credit.
    ///
    /// Supply strata in live view order. Check the agreement and call
    /// [`FixtureConditionedRefresh::frequency_at_close`] at each guarded close,
    /// even when no frequency profile is requested. The acquisition owner
    /// verifies the original receipts, validity and authority independently.
    /// # Errors
    /// Preserve [`Self::begin_refresh`] errors. Reject omitted or crossed
    /// inputs, stale declarations and any surplus or transposed strata.
    pub fn begin_catalogue_refresh(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
        gaps: &[Option<FixtureSeriesDeclaration>],
    ) -> Result<FixtureConditionedRefresh, FixtureConditionedCombinationError> {
        self.seed_refresh(settings, strata, Some(gaps))
    }

    /// Fix the score roster before ranking the actual measured population.
    /// # Errors
    /// Reject a malformed seed without committing scores or forecast history.
    fn seed_refresh(
        &self,
        settings: FixtureConditionedCombinationParameters,
        strata: &[FixturePrincipalStratum],
        catalogue: Option<&[Option<FixtureSeriesDeclaration>]>,
    ) -> Result<FixtureConditionedRefresh, Failure> {
        let limit: FixtureRootDistanceLimit = self.distance_limit().ok_or(Failure::Catalogue)?;
        let views: &[FixtureConditionedView<'_>] = self.views();
        let anchor: &FixtureConditionedView<'_> = views.first().ok_or(Failure::Catalogue)?;
        let mut first_midpoint: MonotonicNs = anchor.first_midpoint_floor();
        let population: usize = catalogue.map_or(views.len(), <[_]>::len);
        let mut originals: [Option<OriginalSeries>; MAX_SUPPORTERS] =
            [const { None }; MAX_SUPPORTERS];
        let active: &mut [Option<OriginalSeries>] =
            originals.get_mut(..population).ok_or(Failure::Catalogue)?;
        let mut labels: [NonZeroU64; MAX_SUPPORTERS] = [NonZeroU64::MIN; MAX_SUPPORTERS];
        let mut positions: [usize; MAX_SUPPORTERS] = [0; MAX_SUPPORTERS];
        let order: &mut [usize] = positions.get_mut(..views.len()).ok_or(Failure::Catalogue)?;
        let mut live = order.iter_mut().zip(views);
        for (index, slot) in active.iter_mut().enumerate() {
            if let Some(gaps) = catalogue {
                let label: NonZeroU64 = u64::try_from(index + 1)
                    .ok()
                    .and_then(NonZeroU64::new)
                    .ok_or(Failure::Invariant)?;
                labels[index] = label;
                if let Some(declaration) = gaps[index] {
                    *slot = Some(
                        OriginalSeries::unmeasured(declaration, label, anchor)
                            .ok_or(Failure::Catalogue)?,
                    );
                    continue;
                }
            }
            let (position, view): (&mut usize, &FixtureConditionedView<'_>) =
                live.next().ok_or(Failure::Catalogue)?;
            if catalogue.is_some() && view.interval().label() != labels[index] {
                return Err(Failure::Catalogue);
            }
            *position = index;
            first_midpoint = first_midpoint.min(view.first_midpoint_floor());
            *slot = Some(OriginalSeries::capture(view).ok_or(Failure::Series { index })?);
        }
        if live.next().is_some() {
            return Err(Failure::Catalogue);
        }
        let event: ConditionedEvent<'_> = if catalogue.is_some() {
            self.check_catalogue_strata(strata)?;
            ConditionedEvent::Catalogue(settings.principal, &labels[..population])
        } else {
            ConditionedEvent::Seed(settings.principal)
        };
        let (scores, observation): (FixturePrincipalState, FixtureReferenceUpdate) =
            self.rank_and_combine(settings, strata, event)?;
        FixtureConditionedRefresh {
            settings,
            limit,
            originals,
            first_midpoint,
            order: if catalogue.is_some() {
                RefreshOrder::Catalogue
            } else {
                RefreshOrder::Views
            },
            scores,
            next: 0,
            observation,
            frequency: None,
            predecessor: None,
        }
        .finish(self, order)
    }

    /// Only measured views may supply a stratum. The generic score engine
    /// also supports unordered metadata for other callers.
    /// # Errors
    /// Reject extra, missing or crossed stratum declarations before ranking.
    fn check_catalogue_strata(&self, strata: &[FixturePrincipalStratum]) -> Result<(), Failure> {
        if strata.len() != self.views().len()
            || self.views().iter().zip(strata).any(
                |(view, stratum): (&FixtureConditionedView<'_>, &FixturePrincipalStratum)| {
                    view.interval().label() != stratum.source_id()
                },
            )
        {
            return Err(Failure::Catalogue);
        }
        Ok(())
    }
}

/// One historical score decision in original catalogue order. Copying this
/// record grants no update credit, fresh measurement or clock authority.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "distinguish a retained choice from a new reference"]
pub struct FixtureReferenceUpdate {
    /// Outcome of selection and pending observation accounting.
    kind: FixturePrincipalOutcomeKind,
    /// Sole renewed position, absent on the initial full comparison.
    updated: Option<usize>,
    /// Current witness position, including a retained principal.
    principal: Option<usize>,
    /// Only the current event's newly earned estimate.
    estimate: Option<FixtureConditionedCombination>,
}

impl fmt::Debug for FixtureReferenceUpdate {
    /// Redact position, timing, credit and numerical results.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureReferenceUpdate { .. }")
    }
}

impl FixtureReferenceUpdate {
    /// Distinguish agreement loss, waiting, retention and a fresh reference.
    #[must_use]
    pub const fn kind(&self) -> FixturePrincipalOutcomeKind {
        self.kind
    }

    /// Return the original stepped position, including a checked nonvoter,
    /// or none on the initial comparison. This does not indicate credit.
    #[must_use]
    pub const fn updated_position(&self) -> Option<usize> {
        self.updated
    }

    /// Identify the chosen original witness, if any. It can differ from
    /// the position most recently updated.
    #[must_use]
    pub const fn principal_position(&self) -> Option<usize> {
        self.principal
    }

    /// Borrow this decision's estimate only when the reference had credit.
    #[must_use]
    pub const fn estimate(&self) -> Option<&FixtureConditionedCombination> {
        self.estimate.as_ref()
    }
}

/// Only a guarded catalogue may trade its single terminal loan for more
/// measurements. Keep that choice with the scores and original roster.
#[derive(Clone, Copy, Eq, PartialEq)]
enum RefreshOrder {
    /// Direct numerical refresh with just the original views.
    Views,
    /// Full catalogue with a choice at the last replacement.
    Catalogue,
    /// One further pass on the original clock without a terminal loan.
    Confirmation,
}

/// The checked rules that earned one catalogue result. The available
/// population and its effective majority are observations, not settings.
#[derive(Clone, Copy)]
pub(crate) struct CatalogueLimits {
    /// Configured quorum before applying the majority of working operators.
    minimum: crate::FixtureMinimum,
    /// Exact inclusive per-source ceiling before compatibility filtering.
    distance: FixtureRootDistanceLimit,
}

impl PartialEq for CatalogueLimits {
    /// Distinguish settings even if they admitted the same measurements.
    fn eq(&self, other: &Self) -> bool {
        let Self { minimum, distance } = self;
        minimum.get() == other.minimum.get() && distance.same_input(other.distance)
    }
}

impl Eq for CatalogueLimits {}

impl CatalogueLimits {
    /// Check fresh settings before using earlier votes or a prediction.
    /// An agreement without an explicit ceiling cannot establish continuity.
    fn matches(self, agreement: &FixtureConditionedAgreement<'_, '_>) -> bool {
        self.minimum.get() == usize::from(agreement.threshold().configured())
            && agreement
                .distance_limit()
                .is_some_and(|limit: FixtureRootDistanceLimit| -> bool {
                    self.distance.same_input(limit)
                })
    }
}

/// Scores and pending observations for one ordered laboratory refresh.
/// The mathematical inputs are declarations. The acquisition owner must
/// also verify original receipts, current authority and comparison closure.
/// Consume each state once. Dropping it ends this sequence without effects.
#[must_use = "inspect the observation or continue the original refresh"]
pub struct FixtureConditionedRefresh {
    /// Fixed before the initial selection.
    settings: FixtureConditionedCombinationParameters,
    /// Original ceiling, checked for all positions at each comparison.
    limit: FixtureRootDistanceLimit,
    /// Bounded original declarations, replaced at exactly one position per event.
    originals: [Option<OriginalSeries>; MAX_SUPPORTERS],
    /// Earliest measured input to the original scores, including dissenters.
    /// Renewals cannot predate the preceding evaluation. Replacing the last
    /// seed series therefore never moves this bound.
    first_midpoint: MonotonicNs,
    /// One-based catalogues require a stratum for each live view in order.
    order: RefreshOrder,
    /// Same score and credit owner as the checked single-source event path.
    /// Keeps the configured minimum even when the working majority changes.
    scores: FixturePrincipalState,
    /// Next position in the original catalogue.
    next: usize,
    /// Outcome of the latest completed calculation.
    observation: FixtureReferenceUpdate,
    /// Optional model history and forecast for this exact evaluation.
    frequency: Option<FixtureConditionedFrequency>,
    /// Retained only to recheck an operand of this round's successful update.
    predecessor: Option<LearnedRate>,
}

impl fmt::Debug for FixtureConditionedRefresh {
    /// Never disclose original observations or pending choices.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedRefresh { .. }")
    }
}

impl FixtureConditionedRefresh {
    /// Copy the checked quorum and distance ceiling from the original
    /// comparison. A correction can replace the chart and all its views,
    /// so the working majority and measured distances cannot identify these.
    pub(crate) const fn catalogue_limits(&self) -> CatalogueLimits {
        CatalogueLimits {
            minimum: self.scores.minimum(),
            distance: self.limit,
        }
    }

    /// Read exactly the position that the next ordered advance will consume.
    /// No pending replacement or an unmeasured original gives no window.
    pub(crate) fn outgoing_projection(&self) -> Option<ProjectionWindow> {
        self.originals.get(self.next)?.as_ref()?.projection_window()
    }

    /// Only a complete ordered catalogue can transfer its terminal credit.
    /// Check the original roster even if the working population shrank.
    /// # Errors
    /// A seed, prefix, plain refresh or confirmation has no terminal loan.
    pub(crate) fn require_terminal_catalogue(&self) -> Result<(), Failure> {
        if self.order == RefreshOrder::Catalogue
            && self.next == self.scores.roster_len()
            && self
                .observation
                .updated_position()
                .is_some_and(|position: usize| -> bool {
                    position.checked_add(1) == Some(self.next)
                })
        {
            Ok(())
        } else {
            Err(Failure::Catalogue)
        }
    }

    /// Start again at position zero after a successful guarded close.
    /// Keep all evidence, comparisons, remaining credit and the learned rate.
    /// # Errors
    /// Refuse any state that cannot surrender its original terminal loan.
    pub(crate) fn confirm_catalogue(&mut self) -> Result<(), Failure> {
        self.require_terminal_catalogue()?;
        self.order = RefreshOrder::Confirmation;
        self.next = 0;
        Ok(())
    }

    /// Include the full original pass even if some replacements earned
    /// no estimate. Two passes of at most sixteen positions fit in usize.
    fn replacements(&self) -> usize {
        match self.order {
            RefreshOrder::Views | RefreshOrder::Catalogue => self.next,
            RefreshOrder::Confirmation => self.scores.roster_len() + self.next,
        }
    }

    /// Read the historical result without advancing any score.
    pub const fn observation(&self) -> FixtureReferenceUpdate {
        self.observation
    }

    /// A comparison has an ordinal even when no reference was earned.
    /// # Errors
    /// Preserve an impossible ordinal as an invariant failure.
    pub(crate) fn comparison_round(&self) -> Result<NonZeroU64, Failure> {
        u64::try_from(self.replacements())
            .ok()
            .and_then(|index: u64| -> Option<u64> { index.checked_add(1) })
            .and_then(NonZeroU64::new)
            .ok_or(Failure::Invariant)
    }

    /// Include the measurements behind the scores even after replacement.
    /// Gaps make no contribution until a checked renewal supplies a series.
    pub(crate) fn measured_since(&self, bound: MonotonicNs) -> bool {
        self.first_midpoint >= bound
    }

    /// Borrow the original input at the restored principal position. An
    /// unmeasured or non-emitting comparison has no such observation.
    pub(crate) fn reference_origin(&self) -> Option<(&ExactObservationRow, MonotonicNs)> {
        let index: usize = self.estimate()?.principal_position();
        self.originals.get(index)?.as_ref()?.newest_input()
    }

    /// Borrow only the current emission, independently of optional learning.
    pub(crate) const fn estimate(&self) -> Option<&FixtureConditionedCombination> {
        self.observation.estimate()
    }

    /// Read the actual evaluation time without advancing the producer.
    pub(crate) fn evaluated_at(&self) -> MonotonicNs {
        self.scores.evaluated_at()
    }

    /// Retain the checked closing projection with the same learned model.
    /// # Errors
    /// Preserve a lost prerequisite, including an expired absence.
    pub(crate) fn close_frequency(&mut self, at: MonotonicNs) -> Result<(), Failure> {
        self.frequency = self.frequency_at_close(at)?;
        Ok(())
    }

    /// Replace just the next source with a later association on the same path.
    /// Supply that replacement and all other still-live views in original
    /// order, with one stratum per live label. Catalogue strata follow the
    /// views in order. Omit a retained series exactly when an original
    /// contributor has passed its inclusive cutoff at projection. A declared
    /// gap must stay current until replaced. Either position can return only
    /// on its own fresh replacement.
    /// The original inputs of all other live sources, including nonvoters,
    /// must be identical. Keep the same configured quorum. A refusal
    /// terminates this sequence. Preserve the original clock and recheck
    /// both agreement and requested model support at close, as for the seed.
    /// Missing or refused estimates cannot renew an older model.
    /// # Errors
    /// Refuse an exhausted or changed population, a stale, missing or crossed
    /// series, inconsistent strata or the first failed numerical operation.
    pub fn advance(
        self,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        strata: &[FixturePrincipalStratum],
    ) -> Result<Self, FixtureConditionedCombinationError> {
        let floor: MonotonicNs = self.scores.evaluated_at();
        self.advance_after(agreement, strata, floor, None)
    }

    /// Consume the same ordered state with the reference receiver's closing
    /// bound when available. Plain scoring knows only the prior projection.
    /// # Errors
    /// Preserve the ordered refresh refusals and reject a replacement
    /// beginning before either bound, down to the exact half tick.
    pub(crate) fn advance_after(
        mut self,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        strata: &[FixturePrincipalStratum],
        floor: MonotonicNs,
        withheld: Option<(FixtureSeriesDeclaration, MonotonicNs)>,
    ) -> Result<Self, FixtureConditionedCombinationError> {
        let population: usize = self.scores.roster_len();
        if self.next >= population {
            return Err(Failure::Complete);
        }
        if !self.catalogue_limits().matches(agreement) {
            return Err(Failure::Catalogue);
        }
        // The locked acquisition can withhold only the position whose
        // turn it is. Match its new association before excluding the old
        // fit. Every other live view, including every dissenter, remains due.
        let views: &[FixtureConditionedView<'_>] = agreement.views();
        let anchor: &FixtureConditionedView<'_> = views.first().ok_or(Failure::Invariant)?;
        let at: MonotonicNs = anchor.fit().projected_at();
        let floor: MonotonicNs = floor.max(self.scores.evaluated_at());
        if let Some((declaration, sent)) = withheld {
            if self.order == RefreshOrder::Views {
                return Err(Failure::Catalogue);
            }
            let index: usize = self.next;
            let slot: &mut Option<OriginalSeries> =
                self.originals.get_mut(index).ok_or(Failure::Invariant)?;
            let prior: &OriginalSeries = slot.as_ref().ok_or(Failure::Invariant)?;
            *slot = Some(
                prior
                    .replace_unmeasured(declaration, sent, floor, anchor)
                    .ok_or(Failure::Renewal { index })?,
            );
        }
        let mut positions: [usize; MAX_SUPPORTERS] = [0; MAX_SUPPORTERS];
        let order: &mut [usize] = positions.get_mut(..views.len()).ok_or(Failure::Catalogue)?;
        let mut live = order.iter_mut();
        for (index, slot) in self.originals.iter().take(population).enumerate() {
            let prior: &OriginalSeries = slot.as_ref().ok_or(Failure::Invariant)?;
            if (index != self.next || withheld.is_some()) && prior.is_unmeasured() {
                if prior.expired_at(at) {
                    return Err(Failure::Catalogue);
                }
            } else if index == self.next || !prior.expired_at(at) {
                *live.next().ok_or(Failure::Catalogue)? = index;
            }
        }
        if live.next().is_some() {
            return Err(Failure::Catalogue);
        }
        for (&index, view) in order.iter().zip(views) {
            let slot: &mut Option<OriginalSeries> =
                self.originals.get_mut(index).ok_or(Failure::Invariant)?;
            let prior: &OriginalSeries = slot.as_ref().ok_or(Failure::Invariant)?;
            let current: OriginalSeries =
                OriginalSeries::capture(view).ok_or(Failure::Series { index })?;
            if index == self.next {
                if !current.renews(prior, floor) {
                    return Err(Failure::Renewal { index });
                }
                *slot = Some(current);
            } else if !current.same_input(prior) {
                return Err(Failure::Changed { index });
            }
        }
        let changed: Option<usize> = order.iter().position(|&index: &usize| index == self.next);
        if changed.is_some() == withheld.is_some() {
            return Err(Failure::Invariant);
        }
        if self.order != RefreshOrder::Views {
            agreement.check_catalogue_strata(strata)?;
        }
        (self.scores, self.observation) = agreement.rank_and_combine(
            self.settings,
            strata,
            ConditionedEvent::Renewal(&self.scores, changed),
        )?;
        self.next += 1;
        self.finish(agreement, order)
    }

    /// Retrieve the chosen live view before mapping all decisions, witnesses
    /// and learned principal positions back to the original acquisition order.
    /// # Errors
    /// Refuse a crossed position or a failed model update as one operation.
    fn finish(
        mut self,
        agreement: &FixtureConditionedAgreement<'_, '_>,
        order: &[usize],
    ) -> Result<Self, Failure> {
        let population: usize = self.scores.roster_len();
        let views: &[FixtureConditionedView<'_>] = agreement.views();
        let chosen: Option<&FixtureConditionedView<'_>> = self
            .observation
            .principal
            .and_then(|index: usize| views.get(index));
        let membership: FixtureConditionedMembership = agreement
            .membership()
            .on_roster(
                order,
                self.originals.get(..population).ok_or(Failure::Invariant)?,
            )
            .ok_or(Failure::Invariant)?;
        let position = |index: usize| -> Result<usize, Failure> {
            order.get(index).copied().ok_or(Failure::Invariant)
        };
        self.observation.principal = self.observation.principal.map(position).transpose()?;
        // One step was consumed even if its position has no live index.
        self.observation.updated = self.next.checked_sub(1);
        if let Some(estimate) = &mut self.observation.estimate {
            estimate.restore_positions(order, population)?;
        }
        self.update_frequency(chosen, membership)?;
        Ok(self)
    }
}

/// Numerical memory of one accepted reference on a continuous monotonic
/// chart. Its old source need not still be a voter. The original arrival,
/// row and reference epoch cannot be relabelled by a later projection.
#[derive(Clone, Copy)]
struct LearnedRate {
    /// One-based comparison ordinal within the current refresh.
    round: NonZeroU64,
    /// Position of the principal that actually earned the estimate.
    position: usize,
    /// Exact newest row of that principal, including the midpoint half tick.
    row: ExactObservationRow,
    /// Original trailing receive, used solely as the age origin.
    received: MonotonicNs,
    /// Evaluation epoch of the combined phase, used as the growth origin.
    epoch: MonotonicNs,
    /// Original admission, growth and age limits, independent of later requests.
    profile: FixtureFrequencyProfile,
    /// Saved even when a later fit keeps this model instead of replacing it.
    limits: CatalogueLimits,
    /// Exact fault premise that earned this displacement, including absent support.
    budget: Option<FixtureOperatorFaultBudget>,
    /// Conditional oscillator rate, skew, residual and arithmetic bounds.
    prior: FrequencyPrior,
    /// Combined phase and its arithmetic companion at the epoch.
    anchor: FrequencyAnchor,
    /// Furthest supported Q33 tick from that anchor, including arithmetic
    /// error. Missing for empty or unrequested support at the earned epoch.
    displacement_q33: Option<u64>,
    /// Statistical phase uncertainty from this same estimate.
    phase_sd: f64,
    /// Statistical rate uncertainty, separate from model skew.
    rate_sd: f64,
}

impl PartialEq for LearnedRate {
    /// Preserve every input and numerical bit including signed zero.
    fn eq(&self, other: &Self) -> bool {
        let Self {
            round,
            position,
            row,
            received,
            epoch,
            profile,
            limits,
            budget,
            prior,
            anchor,
            displacement_q33,
            phase_sd,
            rate_sd,
        } = self;
        *round == other.round
            && *position == other.position
            && row.same_input(&other.row)
            && *received == other.received
            && *epoch == other.epoch
            && *profile == other.profile
            && *limits == other.limits
            && *budget == other.budget
            && *prior == other.prior
            && *anchor == other.anchor
            && *displacement_q33 == other.displacement_q33
            && phase_sd.to_bits() == other.phase_sd.to_bits()
            && rate_sd.to_bits() == other.rate_sd.to_bits()
    }
}

impl Eq for LearnedRate {}

impl LearnedRate {
    /// Learn at the actual selected view, which may have earned its pending
    /// observation during a different position's replacement.
    /// # Errors
    /// Reject mismatched contributor identity, skew or unsupported arithmetic
    /// before replacing any supported prior.
    fn learn(
        profile: FixtureFrequencyProfile,
        limits: CatalogueLimits,
        previous: Option<&Self>,
        round: NonZeroU64,
        estimate: &FixtureConditionedCombination,
        chosen: &FixtureConditionedView<'_>,
    ) -> Result<Self, FixtureFrequencyError> {
        let row: ExactObservationRow = *chosen.fit().newest_row();
        let latest: FixtureContributor = *chosen
            .contributors()
            .last()
            .ok_or(FixtureFrequencyError::ValidationInvariant)?;
        if latest.key() != row.observation_key() {
            return Err(FixtureFrequencyError::ValidationInvariant);
        }
        let skew: f64 = estimate.tracking_skew_seconds_per_second();
        profile.check_measured_skew(skew)?;
        let numeric = |source: FixtureFrequencyNumericError| -> FixtureFrequencyError {
            FixtureFrequencyError::Numeric { source }
        };
        let prior: FrequencyPrior = FrequencyPrior::learn(
            previous.map(|model: &Self| -> FrequencyPrior { model.prior }),
            estimate.phase_rate_seconds_per_second(),
            estimate.rate_roundoff_seconds_per_second(),
            skew,
        )
        .map_err(numeric)?;
        let anchor: FrequencyAnchor =
            FrequencyAnchor::new(estimate.phase_seconds(), estimate.phase_roundoff_seconds())
                .map_err(numeric)?;
        Ok(Self {
            round,
            position: estimate.principal_position(),
            row,
            received: latest.received_at(),
            epoch: chosen.fit().projected_at(),
            profile,
            limits,
            budget: estimate
                .operator_support()
                .as_ref()
                .map(FixtureOperatorSupport::budget),
            prior,
            anchor,
            displacement_q33: estimate.maximum_displacement_q33(),
            phase_sd: estimate.phase_standard_deviation_seconds(),
            rate_sd: estimate.rate_standard_deviation_seconds_per_second(),
        })
    }

    /// Evaluate the original rate at an original or rebased phase anchor.
    /// Neither the age nor the uncertainty restarts on the replacement chart.
    /// # Errors
    /// Refuse reversal, age, outward growth or numerical failure.
    fn evaluate(
        &self,
        anchor: &FrequencyAnchor,
        at: MonotonicNs,
    ) -> Result<ForecastPoint, FixtureFrequencyError> {
        let (prediction, age): (FrequencyPrediction, MonotonicDurationNs) = self
            .profile
            .predict_at(&self.prior, anchor, self.received, self.epoch, at)?;
        Ok(ForecastPoint {
            prediction,
            at,
            age,
        })
    }

    /// Predict from the last earned estimate without renewing it.
    /// # Errors
    /// Preserve failure of the original profile at this query.
    fn forecast(
        self,
        at: MonotonicNs,
    ) -> Result<FixtureConditionedForecast, FixtureFrequencyError> {
        Ok(FixtureConditionedForecast {
            model: self,
            point: self.evaluate(&self.anchor, at)?,
        })
    }
}

/// One conditional prediction at projection or checked close. This is a
/// historical observation only. It cannot provide a vote, a fresh sample,
/// physical calibration, holdover eligibility or correction authority.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "distinguish prediction from a newly earned reference"]
pub struct FixtureConditionedForecast {
    /// Immutable measurement provenance and learned model.
    model: LearnedRate,
    /// Prediction and timing at the requested evaluation.
    point: ForecastPoint,
}

/// Keep the evaluation together without storing a second learned model.
/// Only the model's checked prediction step constructs these values.
#[derive(Clone, Copy, Eq, PartialEq)]
struct ForecastPoint {
    /// Predicted phase, deterministic error and separate model growth.
    prediction: FrequencyPrediction,
    /// Common projection, closing or settlement receipt instant.
    at: MonotonicNs,
    /// Exact elapsed time since the original selected receive.
    age: MonotonicDurationNs,
}

/// A historical prediction on the replacement chart at receipt of a known
/// aggregate delivery. Its learned source can predate the latest emission.
/// Join to the guarded closing forecast for the original uncertainty and
/// admission decision. This value grants no authority to continue or actuate.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "reconcile the learned source and clock before retaining this prediction"]
pub struct FixtureSettledPrediction {
    /// The exact learned inputs and prediction at the guarded close. The same
    /// principal row can participate in two different combined estimates.
    origin: FixtureConditionedForecast,
    /// Terminal operation that delivered movement.
    ordinal: NonZeroU64,
    /// Full composed mapping on which the point was evaluated.
    frames: FixtureChartFrames,
    /// Inclusive domain of the actual composed transformation.
    domain: FixtureChartDomain,
    /// Aggregate delivery applied at the learned epoch, before extrapolation.
    shifted: FrequencyAnchor,
    /// Query at receipt, retaining the original age and separate enclosures.
    point: ForecastPoint,
}

impl fmt::Debug for FixtureSettledPrediction {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureSettledPrediction { .. }")
    }
}

impl FixtureSettledPrediction {
    /// Evaluate the original model on the delivered chart, keeping the
    /// observation age and the growth epoch distinct. The shifted anchor
    /// already includes the confirmed aggregate, exactly once.
    /// # Errors
    /// Refuse reversal across acknowledgement, domain, age or growth failure.
    fn evaluate(&self, at: MonotonicNs) -> Result<ForecastPoint, FixtureFrequencyError> {
        self.domain.check_query(self.point.at, at)?;
        self.origin.model.evaluate(&self.shifted, at)
    }

    /// Freeze fresh support minus the historical forecast at the common
    /// projection, before selecting or learning from this population. The
    /// configuration must be unchanged, including the original quorum and
    /// distance ceiling. The working majority may change. The issuer must
    /// still cover each full capture bracket and hold the original mappings
    /// through publication.
    /// # Errors
    /// Refuse a foreign chart, pre-delivery contributor, expired prediction,
    /// absent or incompatible support, or unsupported arithmetic. No vote
    /// or reference changes.
    pub fn prepare_difference<'a>(
        &'a self,
        agreement: &'a FixtureConditionedAgreement<'a, 'a>,
    ) -> Result<FixturePendingSettledDifference<'a>, FixtureConditionedCombinationError> {
        let first: &FixtureConditionedView<'_> =
            agreement.views().first().ok_or(Failure::Invariant)?;
        // Agreement already established common projection and chart labels.
        let chart: crate::DeclaredObservationContext = first.fit().newest_row().context();
        let model: &LearnedRate = &self.origin.model;
        if chart.configuration_generation() != model.row.context().configuration_generation()
            || chart.clock_generation() != self.frames.target_frame()
            || chart.mapping_generation() != self.frames.target_generation()
        {
            return Err(Failure::Frequency(
                FixtureFrequencyError::ClockContextMismatch,
            ));
        }
        let at: MonotonicNs = first.fit().projected_at();
        let point: ForecastPoint = self.evaluate(at).map_err(Failure::Frequency)?;
        if agreement
            .views()
            .iter()
            .any(|view: &FixtureConditionedView<'_>| -> bool {
                view.first_midpoint_floor() < self.point.at
            })
        {
            return Err(Failure::Frequency(
                FixtureFrequencyError::QueryBeforeReference,
            ));
        }
        let budget: FixtureOperatorFaultBudget =
            model.budget.ok_or(Failure::IncompatibleSupport)?;
        let displacement: u64 = model.displacement_q33.ok_or(Failure::IncompatibleSupport)?;
        let support: FixtureOperatorSupport = agreement
            .operator_support(budget)
            .map_err(Failure::Support)?;
        let bounds: (i64, i64) = support.bounds_q33().ok_or(Failure::IncompatibleSupport)?;
        if !model.limits.matches(agreement) {
            return Err(Failure::IncompatibleSupport);
        }
        let label: u64 = model.row.context().logical_source().get();
        let difference: (i128, i128) = support_difference(label, &point, displacement, bounds)
            .map_err(Failure::Displacement)?;
        Ok(FixturePendingSettledDifference {
            settled: self,
            agreement,
            support,
            projection: at,
            age: point.age,
            difference,
        })
    }

    /// Match every learned value and the closing evaluation, including
    /// uncertainty and signed zero. The owner still checks live chart custody.
    #[must_use]
    pub fn follows(&self, closed: &FixtureConditionedForecast) -> bool {
        self.origin == *closed
            && self.point.at >= closed.evaluated_at()
            && self.point.at.duration_since(self.received_at()) == Ok(self.point.age)
    }

    /// Earned round of the learned model.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.origin.emitted_round()
    }

    /// Original learned observation's receipt time.
    #[must_use]
    pub const fn received_at(&self) -> MonotonicNs {
        self.origin.received_at()
    }

    /// Original anchor epoch, preserved across the displacement.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.origin.projected_at()
    }

    /// Consumed aggregate operation.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.ordinal
    }

    /// Full source and destination of the composed chart.
    #[must_use]
    pub const fn frames(&self) -> FixtureChartFrames {
        self.frames
    }

    /// Time the controller received the acknowledged movement.
    #[must_use]
    pub const fn evaluated_at(&self) -> MonotonicNs {
        self.point.at
    }

    /// Monotonic time from the original receipt through acknowledgement.
    #[must_use]
    pub const fn evidence_age(&self) -> MonotonicDurationNs {
        self.point.age
    }

    /// Signed phase after displacement and drift, in seconds.
    #[must_use]
    pub const fn nominal_phase_seconds(&self) -> f64 {
        self.point.prediction.phase()
    }

    /// Deterministic absolute arithmetic enclosure, in seconds.
    #[must_use]
    pub const fn phase_roundoff_seconds(&self) -> f64 {
        self.point.prediction.phase_error()
    }

    /// Conditional model growth over the original elapsed interval, in seconds.
    #[must_use]
    pub const fn added_growth_seconds(&self) -> f64 {
        self.point.prediction.growth()
    }

    /// Upper bound tested against the exclusive growth cap, in seconds.
    #[must_use]
    pub const fn added_growth_upper_seconds(&self) -> f64 {
        self.point.prediction.growth_upper()
    }
}

/// A projected comparison bound to both original inputs. Dropping it has no
/// effect. Only the checked close reveals its signed bounds.
#[must_use = "close against the actual published support or discard the comparison"]
pub struct FixturePendingSettledDifference<'a> {
    /// Exact delivered model, its profile, domain and operation.
    settled: &'a FixtureSettledPrediction,
    /// Borrow this population until all of its original cutoffs were checked.
    agreement: &'a FixtureConditionedAgreement<'a, 'a>,
    /// Includes the working count and the fault assumption, even for equal hulls.
    support: FixtureOperatorSupport,
    /// Common group instant before learning.
    projection: MonotonicNs,
    /// Historical age at projection, with no credit for delivery.
    age: MonotonicDurationNs,
    /// Crosswise signed support minus the delivered forecast in Q33 ticks.
    difference: (i128, i128),
}

impl FixturePendingSettledDifference<'_> {
    /// Release the frozen difference only for matching current support.
    /// The second forecast evaluation validates continued eligibility and
    /// never moves the comparison to a different instant.
    /// # Errors
    /// Refuse changed support, invalid closing time, expired inputs or old
    /// forecast failure. The owner checks live authority separately.
    pub fn close(
        self,
        current: FixtureOperatorSupport,
        closing: MonotonicNs,
    ) -> Result<FixtureSettledDifference, FixtureConditionedCombinationError> {
        if self.support != current {
            return Err(Failure::IncompatibleSupport);
        }
        self.agreement
            .check_closing_time(closing)
            .map_err(Failure::Closing)?;
        self.settled.evaluate(closing).map_err(Failure::Frequency)?;
        Ok(FixtureSettledDifference {
            ordinal: self.settled.ordinal,
            prior_round: self.settled.emitted_round(),
            projection: self.projection,
            age: self.age,
            bounds_q33: self.difference,
        })
    }
}

/// Historical observation on the successor chart. No polling credit, clock
/// authority, estimator input or evidence of independence follows from it.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "inspect the original operation, model age and signed bounds"]
pub struct FixtureSettledDifference {
    /// The operation whose acknowledged movement shifted the forecast.
    ordinal: NonZeroU64,
    /// The old learned round, which can predate its last emission.
    prior_round: NonZeroU64,
    /// The common instant of fresh support and historical prediction.
    projection: MonotonicNs,
    /// Time since the original learned receive at that instant.
    age: MonotonicDurationNs,
    /// Outward signed Q33 enclosure.
    bounds_q33: (i128, i128),
}

impl fmt::Debug for FixtureSettledDifference {
    /// Redact observations, labels and timing.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureSettledDifference { .. }")
    }
}

impl FixtureSettledDifference {
    /// Original consumed correction ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.ordinal
    }

    /// Original learned comparison round.
    #[must_use]
    pub const fn prior_round(&self) -> NonZeroU64 {
        self.prior_round
    }

    /// Common projection before fresh learning.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.projection
    }

    /// Age from the original principal receive to that projection.
    #[must_use]
    pub const fn evidence_age(&self) -> MonotonicDurationNs {
        self.age
    }

    /// Lower and upper possible support minus forecast, in signed Q33 ticks.
    #[must_use]
    pub const fn bounds_q33(&self) -> (i128, i128) {
        self.bounds_q33
    }
}

impl fmt::Debug for FixtureConditionedForecast {
    /// Omit time, roster identity and numerical results.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedForecast { .. }")
    }
}

impl FixtureConditionedForecast {
    /// Original one-based comparison ordinal of the last accepted update.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.model.round
    }
    /// Original selected catalogue position of that reference.
    #[must_use]
    pub const fn principal_position(&self) -> usize {
        self.model.position
    }
    /// Original principal row, including the exact midpoint and chart labels.
    #[must_use]
    pub const fn newest_row(&self) -> &ExactObservationRow {
        &self.model.row
    }
    /// Unchanged trailing receive of that row.
    #[must_use]
    pub const fn received_at(&self) -> MonotonicNs {
        self.model.received
    }
    /// Time at which the earned phase was projected.
    #[must_use]
    pub const fn projected_at(&self) -> MonotonicNs {
        self.model.epoch
    }
    /// Common instant of the current prediction.
    #[must_use]
    pub const fn evaluated_at(&self) -> MonotonicNs {
        self.point.at
    }
    /// Exact age since receipt at the common prediction instant.
    #[must_use]
    pub const fn evidence_age(&self) -> MonotonicDurationNs {
        self.point.age
    }
    /// Learned positive-behind phase rate.
    #[must_use]
    pub const fn mean_seconds_per_second(&self) -> f64 {
        self.model.prior.mean()
    }
    /// Arithmetic bound on the learned rate.
    #[must_use]
    pub const fn mean_roundoff_seconds_per_second(&self) -> f64 {
        self.model.prior.mean_error()
    }
    /// Conditional model skew including rate disagreement.
    #[must_use]
    pub const fn skew_seconds_per_second(&self) -> f64 {
        self.model.prior.skew()
    }
    /// Arithmetic bound on the skew.
    #[must_use]
    pub const fn skew_roundoff_seconds_per_second(&self) -> f64 {
        self.model.prior.skew_error()
    }
    /// Latest assimilated rate minus the learned mean.
    #[must_use]
    pub const fn residual_seconds_per_second(&self) -> f64 {
        self.model.prior.residual()
    }
    /// Arithmetic bound on the residual.
    #[must_use]
    pub const fn residual_roundoff_seconds_per_second(&self) -> f64 {
        self.model.prior.residual_error()
    }
    /// Combined positive-behind phase at the original projection.
    #[must_use]
    pub const fn anchor_phase_seconds(&self) -> f64 {
        self.model.anchor.phase()
    }
    /// Arithmetic bound on the phase anchor.
    #[must_use]
    pub const fn anchor_roundoff_seconds(&self) -> f64 {
        self.model.anchor.error()
    }
    /// Phase standard deviation of the last assimilated estimate.
    #[must_use]
    pub const fn phase_standard_deviation_seconds(&self) -> f64 {
        self.model.phase_sd
    }
    /// Rate standard deviation of that estimate, independent of skew.
    #[must_use]
    pub const fn rate_standard_deviation_seconds_per_second(&self) -> f64 {
        self.model.rate_sd
    }
    /// Conditional positive-behind phase at the common evaluation instant.
    #[must_use]
    pub const fn nominal_phase_seconds(&self) -> f64 {
        self.point.prediction.phase()
    }
    /// Deterministic phase error at that instant.
    #[must_use]
    pub const fn phase_roundoff_seconds(&self) -> f64 {
        self.point.prediction.phase_error()
    }
    /// Added conditional growth since the original projection.
    #[must_use]
    pub const fn added_growth_seconds(&self) -> f64 {
        self.point.prediction.growth()
    }
    /// Outward upper bound on added growth used at the exclusive cap.
    #[must_use]
    pub const fn added_growth_upper_seconds(&self) -> f64 {
        self.point.prediction.growth_upper()
    }

    /// Compare this predecessor at the new projection with support earned
    /// on the same refresh. Either empty or unrequested support precludes a
    /// difference. Preserve the prior's original uncertainty across renewals.
    /// # Errors
    /// Preserve the first refusal to enclose phase or growth on the Q33 grid.
    fn difference_from(
        &self,
        estimate: &FixtureConditionedCombination,
        membership: FixtureConditionedMembership,
        replacements: usize,
    ) -> Result<Option<FixtureForecastDifference>, FixtureEnclosureError> {
        let Some(displacement): Option<u64> = self.model.displacement_q33 else {
            return Ok(None);
        };
        let Some((low, high)): Option<(i64, i64)> = estimate.operator_support().and_then(
            |support: FixtureOperatorSupport| -> Option<(i64, i64)> { support.bounds_q33() },
        ) else {
            return Ok(None);
        };
        let label: u64 = self.newest_row().context().logical_source().get();
        Ok(Some(FixtureForecastDifference {
            prior_round: self.emitted_round(),
            bounds_q33: support_difference(label, &self.point, displacement, (low, high))?,
            membership,
            replacements,
        }))
    }
}

/// Subtract the outward phase and its full uncertainty from current support.
/// The caller supplies displacement from the same original learned estimate.
/// # Errors
/// Refuse a phase or growth term outside the supported Q33 enclosure.
fn support_difference(
    label: u64,
    point: &ForecastPoint,
    displacement: u64,
    (low, high): (i64, i64),
) -> Result<(i128, i128), FixtureEnclosureError> {
    let phase: FixtureInterval = enclose_labeled_scalars(
        label,
        point.prediction.phase(),
        point.prediction.phase_error(),
    )?
    .0;
    let growth: FixtureInterval =
        enclose_labeled_scalars(label, 0.0, point.prediction.growth_upper())?.0;
    // Subtract intervals crosswise. Both endpoints fit i64, the
    // displacement fits u64 and outward growth fits nonnegative i64.
    // Widening before every operation bounds the magnitude below 2^66.
    let radius: i128 = i128::from(displacement) + i128::from(growth.upper());
    let lower: i128 = i128::from(low) - i128::from(phase.upper()) - radius;
    let upper: i128 = i128::from(high) - i128::from(phase.lower()) + radius;
    Ok((lower, upper))
}

/// Series provenance of one operator in the current outer witness.
/// Neither status certifies independence, freshness at a later time or UTC.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureForecastWitness {
    /// The series passed the renewal check since the previous model was learned.
    Renewed,
    /// This series was already present when the previous model was learned.
    Retained,
}

/// Conditional separation at one projection instant. Subtract the previous
/// prediction range from the new supported offsets. The inclusive hull can
/// span unsupported gaps. This is historical evidence only.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "inspect the signed bounds and the original prediction round"]
pub struct FixtureForecastDifference {
    /// One-based comparison that earned the preceding model.
    prior_round: NonZeroU64,
    /// Inclusive extrema in Q33 ticks, widened before subtraction.
    bounds_q33: (i128, i128),
    /// Current outer vote before numerical exclusions, in original order.
    membership: FixtureConditionedMembership,
    /// Total ordered replacements, including any completed earlier pass.
    replacements: usize,
}

impl fmt::Debug for FixtureForecastDifference {
    /// Keep the original round, offsets and participation private.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureForecastDifference { .. }")
    }
}

impl FixtureForecastDifference {
    /// Round that earned the previous forecast within this ordered refresh.
    #[must_use]
    pub const fn prior_round(&self) -> NonZeroU64 {
        self.prior_round
    }

    /// Inspect one original catalogue position at this comparison. Only a
    /// current outer supporter has a result, even if excluded from the fit.
    /// An out-of-range index, sibling or dissenter returns `None`.
    /// A retained series can join the vote without providing a new observation.
    #[must_use]
    pub fn witness(&self, position: usize) -> Option<FixtureForecastWitness> {
        if self.membership.roles().get(position) != Some(&FixturePositionRole::OuterSupporter) {
            return None;
        }
        // Round one is the seed. The same position can be replaced once in
        // each pass. Use the complete roster, including absent positions.
        let previous: usize = usize::try_from(self.prior_round.get() - 1).ok()?;
        let renewed: std::ops::Range<usize> = previous..self.replacements;
        let second: usize = position.checked_add(self.membership.roles().len())?;
        if renewed.contains(&position) || renewed.contains(&second) {
            Some(FixtureForecastWitness::Renewed)
        } else {
            Some(FixtureForecastWitness::Retained)
        }
    }

    /// New support minus the aged prior, in signed Q33 ticks. A strictly
    /// positive range places Windows further behind than predicted under
    /// the stated assumptions. Containing zero does not establish agreement.
    #[must_use]
    pub const fn bounds_q33(&self) -> (i128, i128) {
        self.bounds_q33
    }
}

/// Model decision paired with the conditional prediction still available
/// at one historical comparison. A refused update may retain an older model.
/// Equality includes any retained closing point, even at the projection time.
#[derive(Clone, Copy, Eq, PartialEq)]
#[must_use = "check both admission and prediction status"]
pub struct FixtureConditionedFrequency {
    /// Result of this comparison only, including consumed but refused credit.
    admission: FixtureFrequencyAdmission,
    /// Supported model at the common evaluation or its original unavailability.
    forecast: Result<FixtureConditionedForecast, FixtureFrequencyError>,
    /// Present only on the checked copy of a supported forecast.
    closing: Option<ForecastPoint>,
    /// Historical comparison on this update alone, fixed at projection.
    difference: Option<Result<FixtureForecastDifference, FixtureEnclosureError>>,
}

impl fmt::Debug for FixtureConditionedFrequency {
    /// Keep model contents and producer details private.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("FixtureConditionedFrequency { .. }")
    }
}

impl FixtureConditionedFrequency {
    /// One-based comparison ordinal and outcome within this refresh.
    #[must_use]
    pub const fn admission(&self) -> FixtureFrequencyAdmission {
        self.admission
    }

    /// Compare a newly learned reference with its predecessor at this
    /// projection, unchanged on the checked closing copy. Absent unless both
    /// models have nonempty operator support. A restart, retained prediction
    /// or refused update supplies no comparison. This grants no vote or effect.
    /// # Errors
    /// A present refusal preserves the enclosure failure independently of
    /// frequency admission and the current estimate.
    #[must_use]
    pub const fn forecast_difference(
        &self,
    ) -> Option<Result<FixtureForecastDifference, FixtureEnclosureError>> {
        self.difference
    }

    /// Borrow the result at the comparison time, without resampling.
    /// # Errors
    /// Report missing, expired or numerically unsupported history.
    pub fn forecast(&self) -> Result<&FixtureConditionedForecast, FixtureFrequencyError> {
        self.forecast
            .as_ref()
            .map_err(|reason: &FixtureFrequencyError| -> FixtureFrequencyError { *reason })
    }

    /// Read the same model evaluated at the checked close. Absent on the
    /// original projection and when [`Self::forecast`] gives a refusal.
    /// This does not sample a clock or renew any evidence.
    #[must_use]
    pub fn closing_forecast(&self) -> Option<FixtureConditionedForecast> {
        self.checked_close().ok()
    }

    /// Check only the forecast retained at the guarded close, at or after
    /// that close on the same monotonic axis. Age still starts at receipt
    /// and growth at projection. The predecessor was needed for comparison
    /// at close, not for this prediction. This borrows historical evidence
    /// without extending it or granting a vote, admission or clock authority.
    /// The caller must separately check the chart and live input limits.
    /// # Errors
    /// Preserve an unavailable forecast, missing close, reversal, expiry
    /// or unsupported arithmetic. No check changes the stored observation.
    pub fn check_forecast_at(&self, at: MonotonicNs) -> Result<(), FixtureFrequencyError> {
        let origin: FixtureConditionedForecast = self.checked_close()?;
        if at < origin.evaluated_at() {
            return Err(FixtureFrequencyError::QueryBeforeReference);
        }
        origin
            .model
            .evaluate(&origin.model.anchor, at)
            .map(|_: ForecastPoint| -> () {})
    }

    /// Join the retained model with its one guarded evaluation.
    /// # Errors
    /// Preserve a refused forecast before checking for a missing close.
    fn checked_close(&self) -> Result<FixtureConditionedForecast, FixtureFrequencyError> {
        Ok(FixtureConditionedForecast {
            model: self.forecast()?.model,
            point: self
                .closing
                .ok_or(FixtureFrequencyError::ValidationInvariant)?,
        })
    }
}

impl FixtureConditionedRefresh {
    /// Use the learned forecast actually retained at close. Re-express its
    /// anchor by total movement once and age from the original receipt. No
    /// second admission, prior update, budget change or readiness transition.
    /// # Errors
    /// Preserve the first unavailable model, missing close, unsupported
    /// displacement or failed prediction, including either exclusive cap.
    pub(crate) fn settled_prediction(
        &self,
        predecessor: &FixtureAffineChart,
        completion: &FixtureRateSettlementCompletion,
        ordinal: NonZeroU64,
        at: MonotonicNs,
    ) -> Result<FixtureSettledPrediction, FixtureFrequencyError> {
        if self.settings.frequency.is_none() {
            return Err(FixtureFrequencyError::Disabled);
        }
        let current: &FixtureConditionedFrequency =
            self.frequency().ok_or(FixtureFrequencyError::NoModel)?;
        let origin: FixtureConditionedForecast = current.checked_close()?;
        if at < origin.evaluated_at() {
            return Err(FixtureFrequencyError::QueryBeforeReference);
        }
        let model: &LearnedRate = &origin.model;
        let (shifted, replacement): (FrequencyAnchor, &FixtureAffineChart) =
            completion.translate_anchor(predecessor, &model.anchor, model.epoch, at)?;
        Ok(FixtureSettledPrediction {
            origin,
            ordinal,
            frames: replacement.frames(),
            domain: replacement.domain(),
            shifted,
            point: model.evaluate(&shifted, at)?,
        })
    }

    /// Update once on the consumed score transition. A pending principal
    /// supplies its own receive time. A missing or refused reference leaves
    /// any supported prior at its old age, without refunding credit.
    /// # Errors
    /// Reject an inconsistent internal ordinal, roster or clock. Numerical
    /// refusals are observations, independent of the score and vote.
    fn update_frequency(
        &mut self,
        principal: Option<&FixtureConditionedView<'_>>,
        membership: FixtureConditionedMembership,
    ) -> Result<(), Failure> {
        let Some(profile): Option<FixtureFrequencyProfile> = self.settings.frequency else {
            return Ok(());
        };
        let at: MonotonicNs = self.scores.evaluated_at();
        let round: NonZeroU64 = self.comparison_round()?;
        self.predecessor = None;
        let retained: Result<FixtureConditionedForecast, FixtureFrequencyError> = match self
            .frequency
        {
            Some(previous) => previous
                .forecast
                .and_then(|value: FixtureConditionedForecast| -> Result<FixtureConditionedForecast,FixtureFrequencyError> { value.model.forecast(at) }),
            None => Err(FixtureFrequencyError::NoModel),
        };
        let mut current: FixtureConditionedFrequency = FixtureConditionedFrequency {
            admission: FixtureFrequencyAdmission::NoReady {
                emitted_round: Some(round),
            },
            forecast: retained,
            closing: None,
            difference: None,
        };
        if let Some(estimate) = self.observation.estimate() {
            let chosen: &FixtureConditionedView<'_> = principal.ok_or(Failure::Invariant)?;
            if chosen.fit().projected_at() != at {
                return Err(Failure::Invariant);
            }
            // Freeze the discrepancy before learning from this estimate.
            // Publish it only if this event earns a replacement model.
            let difference: Option<Result<FixtureForecastDifference, FixtureEnclosureError>> =
                match retained {
                    Ok(prior) => prior
                        .difference_from(estimate, membership, self.replacements())
                        .transpose(),
                    Err(_) => None,
                };
            let previous: Option<LearnedRate> = retained
                .ok()
                .map(|value: FixtureConditionedForecast| -> LearnedRate { value.model });
            match LearnedRate::learn(
                profile,
                self.catalogue_limits(),
                previous.as_ref(),
                round,
                estimate,
                chosen,
            )
            .and_then(
                |model: LearnedRate| -> Result<FixtureConditionedForecast, FixtureFrequencyError> {
                    model.forecast(at)
                },
            ) {
                Ok(result) => {
                    self.predecessor = previous;
                    current.difference = difference;
                    current.admission = FixtureFrequencyAdmission::Accepted {
                        emitted_round: round,
                    };
                    current.forecast = Ok(result);
                }
                Err(reason) => {
                    current.admission = FixtureFrequencyAdmission::Refused {
                        emitted_round: round,
                        reason,
                    };
                }
            }
        }
        self.frequency = Some(current);
        Ok(())
    }

    /// Borrow this comparison's conditional model outcome when requested.
    #[must_use]
    pub const fn frequency(&self) -> Option<&FixtureConditionedFrequency> {
        self.frequency.as_ref()
    }

    /// Check the learning operand and the active model at the same closing
    /// instant as the caller's complete agreement and authority checks.
    /// Return a historical copy with both predictions when supported.
    /// Preserve any original refusal and return `None` for a disabled profile.
    /// Neither admission, scores nor model state change on this read.
    /// # Errors
    /// Refuse reversal or expiry of an absence even without a model. Reject
    /// loss of support for either forecast operand.
    pub fn frequency_at_close(
        &self,
        closing: MonotonicNs,
    ) -> Result<Option<FixtureConditionedFrequency>, FixtureConditionedCombinationError> {
        if self
            .originals
            .iter()
            .flatten()
            .any(|series: &OriginalSeries| series.is_unmeasured() && series.expired_at(closing))
        {
            return Err(Failure::Catalogue);
        }
        if closing < self.scores.evaluated_at() {
            return Err(Failure::Frequency(
                FixtureFrequencyError::QueryBeforeReference,
            ));
        }
        if self.settings.frequency.is_none() {
            return Ok(None);
        }
        let mut current: FixtureConditionedFrequency = self.frequency.ok_or(Failure::Invariant)?;
        if let Some(previous) = self.predecessor {
            previous
                .forecast(closing)
                .map(|_: FixtureConditionedForecast| -> () {})
                .map_err(Failure::Frequency)?;
        }
        if let Ok(original) = current.forecast {
            let closed: FixtureConditionedForecast = original
                .model
                .forecast(closing)
                .map_err(Failure::Frequency)?;
            current.closing = Some(closed.point);
        }
        Ok(Some(current))
    }

    /// Perform [`Self::frequency_at_close`] without retaining its observation.
    /// # Errors
    /// Reject time reversal or loss of support for either operand.
    pub fn check_frequency_at_close(
        &self,
        closing: MonotonicNs,
    ) -> Result<(), FixtureConditionedCombinationError> {
        self.frequency_at_close(closing)
            .map(|_: Option<FixtureConditionedFrequency>| -> () {})
    }
}
