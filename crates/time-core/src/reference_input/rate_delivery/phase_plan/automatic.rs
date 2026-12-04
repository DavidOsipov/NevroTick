/*
Chrony reference.c / local.c provenance for the modified finite request/actual
feedback boundary:
Copyright (C) Richard P. Curnow  1997-2003
Copyright (C) Miroslav Lichvar  2009-2018, 2020, 2022, 2025
Copyright (C) Andy Fiddaman  2024

This program is free software; you can redistribute it and/or modify
it under the terms of version 2 of the GNU General Public License as
published by the Free Software Foundation.

This program is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
General Public License for more details.

You should have received a copy of the GNU General Public License along
with this program; if not, write to the Free Software Foundation, Inc.,
51 Franklin Street, Fifth Floor, Boston, MA 02110-1301, USA.
*/
// SPDX-License-Identifier: GPL-2.0-only
//! Opt-in automatic selection within the existing finite correction owner.
//!
//! R2 separates original-source prediction, finite correction intent and chart
//! debt. No second producer/cursor, clock, native effect or production status is
//! created. Successful work has fixed inline storage; failed Garde validation
//! may allocate its bounded temporary report.

use std::{cmp::Ordering, fmt, num::NonZeroU64};

use garde::Validate;

use super::{
    ControllerBasis, FixtureChartBatch, FixtureChartFrames, FixtureContext,
    FixtureControllerClockMap, FixturePhaseBaseline, FixturePhaseBlocked, FixturePhaseError,
    FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProvenance, FixturePhaseResidualPermission,
    FixturePhaseRetirement, FixturePrincipalStratum, FixtureRateSettlement, FixtureStepError,
    FixtureStepLimits, Issued, MonotonicNs, Obligation, PendingOperation, PhaseDebt, check_now,
    cursor_mapping, step,
};
use crate::regression::{
    AutomaticCompletionInput, AutomaticPhysicalPrediction, AutomaticPrediction,
    AutomaticPredictionInput, FixturePhaseNumericError, FixturePhaseNumericField,
    FixturePhaseNumericIssue,
};

/// Explicit early-update Step window, not a successful-Step or damage budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureStepUpdateWindow {
    /// Never select Step on this opted-in owner.
    Disabled,
    /// Each eligible reference consumes one update, including small updates.
    FirstUpdates(NonZeroU64),
    /// Every eligible reference may select Step.
    Unlimited,
}

/// Checked immutable automatic policy without shipping defaults.
///
/// ```
/// use time_core::{FixtureAutomaticCorrectionProfile, FixtureStepDirections,
///     FixtureStepLimits, FixtureStepUpdateWindow};
/// let limits = FixtureStepLimits::new(1.0, FixtureStepDirections::Both)?;
/// let profile = FixtureAutomaticCorrectionProfile::new(
///     0.25, FixtureStepUpdateWindow::Unlimited, limits)?;
/// assert_eq!(profile.threshold_seconds(), 0.25);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// ```compile_fail,E0451
/// use time_core::{FixtureAutomaticCorrectionProfile, FixtureStepLimits,
///     FixtureStepUpdateWindow};
/// fn bypass(limits: FixtureStepLimits) {
///     let _ = FixtureAutomaticCorrectionProfile {
///         threshold: 0.0, window: FixtureStepUpdateWindow::Unlimited, limits,
///     };
/// }
/// ```
///
/// ```compile_fail,E0616
/// use time_core::FixtureAutomaticCorrectionProfile;
/// fn mutate(profile: &mut FixtureAutomaticCorrectionProfile) {
///     profile.threshold = 0.0;
/// }
/// ```
#[derive(Clone, Copy)]
pub struct FixtureAutomaticCorrectionProfile {
    /// Supported nonnegative strict threshold in displacement seconds.
    threshold: f64,
    /// Immutable reference-update eligibility policy.
    window: FixtureStepUpdateWindow,
    /// Existing checked per-operation Step cap and direction.
    limits: FixtureStepLimits,
}

/// Classify unsupported threshold representation without retaining its value.
fn threshold_issue(value: f64) -> Option<FixturePhaseNumericIssue> {
    if !value.is_finite() {
        Some(FixturePhaseNumericIssue::NonFinite)
    } else if value.is_subnormal() {
        Some(FixturePhaseNumericIssue::Subnormal)
    } else if value < 0.0 {
        Some(FixturePhaseNumericIssue::Negative)
    } else {
        None
    }
}

/// Check the whole immutable profile at the parent profile boundary.
pub(super) fn profile_valid(value: &FixtureAutomaticCorrectionProfile) -> bool {
    threshold_issue(value.threshold).is_none()
        && value.limits.maximum_abs_seconds().is_normal()
        && value.limits.maximum_abs_seconds() > 0.0
}

#[derive(Validate)]
/// Mandatory whole-profile admission; Step limits retain their checked owner.
struct RawProfile {
    #[garde(custom(|value: &FixtureAutomaticCorrectionProfile, (): &()| {
        if profile_valid(value) { Ok(()) }
        else { Err(garde::Error::new("invalid automatic correction profile")) }
    }))]
    /// Whole candidate whose private fields are published only after validation.
    value: FixtureAutomaticCorrectionProfile,
}

impl FixtureAutomaticCorrectionProfile {
    /// Admit an explicit supported threshold/window/Step-limit combination.
    /// # Errors
    /// Reject unsupported thresholds or mandatory validation disagreement.
    pub fn new(
        threshold: f64,
        window: FixtureStepUpdateWindow,
        limits: FixtureStepLimits,
    ) -> Result<Self, FixtureAutomaticError> {
        let raw: RawProfile = RawProfile {
            value: Self {
                threshold,
                window,
                limits,
            },
        };
        let validated: Result<(), garde::Report> = raw.validate();
        if let Some(issue) = threshold_issue(threshold) {
            return Err(FixtureAutomaticError::Configuration {
                source: FixturePhaseNumericError::Input {
                    field: FixturePhaseNumericField::AutomaticThreshold,
                    issue,
                },
            });
        }
        validated.map_err(|_| FixtureAutomaticError::Configuration {
            source: FixturePhaseNumericError::ValidationInvariant,
        })?;
        Ok(raw.value)
    }
    /// Original strict threshold without changing eligibility.
    #[must_use]
    pub const fn threshold_seconds(&self) -> f64 {
        self.threshold
    }
}

/// Local decision only; no variant establishes a production mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureAutomaticSelection {
    /// No useful decision survives in the current context.
    Unavailable,
    /// The accepted reference selected finite Phase work.
    Phase,
    /// The accepted reference selected finite Step work.
    Step,
    /// An admitted reference consumed eligibility but preparation refused.
    Refused,
}

/// Bounded automatic refusal, without raw source/map/validation payloads.
pub enum FixtureAutomaticError {
    /// Explicit policy construction failed.
    Configuration {
        /// Existing numerical configuration cause.
        source: FixturePhaseNumericError,
    },
    /// Existing finite-owner guard failed.
    Phase {
        /// Original bounded phase/lifecycle cause.
        source: FixturePhaseError,
    },
    /// Existing matched-Step preparation failed.
    Step {
        /// Original bounded Step cause.
        source: FixtureStepError,
    },
    /// Current map or affine-clock admission failed.
    ClockMap {
        /// Original bounded map cause.
        source: super::FixtureBaselineError,
    },
    /// Conditional prediction arithmetic failed.
    Prediction {
        /// Original bounded arithmetic/conversion cause.
        source: crate::FixtureChartError,
    },
    /// Known intent accounting failed after actual receipt consumption.
    IntentNumeric {
        /// Exact numerical intent cause.
        source: FixturePhaseNumericError,
    },
    /// The owner was not opted into automatic correction.
    Disabled,
    /// No useful original decision survives.
    NoDecision,
    /// Remaining intent is zero or its interval reaches zero.
    NoUsefulIntent,
    /// The supported absolute physical enclosure crosses the threshold.
    AmbiguousThreshold,
    /// Current prediction is unavailable, unsupported or zero-overlapping.
    CurrentPhysicalUnavailable,
    /// Current predicted point opposes the retained intent point.
    CurrentPhysicalOpposesIntent,
    /// Same-sign current predicted magnitude is below remaining intent.
    CurrentPhysicalBelowIntent,
    /// The retained Step branch no longer has whole-enclosure threshold support.
    StepThresholdNoLongerSupported,
}
impl fmt::Debug for FixtureAutomaticError {
    /// Redact all raw values and retain bounded typed causes separately.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for FixtureAutomaticError {
    /// Format a closed role without rejected input or validation reports.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Configuration { .. } => "automatic correction: configuration",
            Self::Phase { .. } => "automatic correction: phase guard",
            Self::Step { .. } => "automatic correction: step guard",
            Self::ClockMap { .. } => "automatic correction: clock map",
            Self::Prediction { .. } => "automatic correction: prediction arithmetic",
            Self::IntentNumeric { .. } => "automatic correction: intent arithmetic",
            Self::Disabled => "automatic correction: disabled",
            Self::NoDecision => "automatic correction: no decision",
            Self::NoUsefulIntent => "automatic correction: no useful intent",
            Self::AmbiguousThreshold => "automatic correction: ambiguous threshold",
            Self::CurrentPhysicalUnavailable => "automatic correction: prediction unavailable",
            Self::CurrentPhysicalOpposesIntent => "automatic correction: prediction opposes intent",
            Self::CurrentPhysicalBelowIntent => "automatic correction: prediction below intent",
            Self::StepThresholdNoLongerSupported => {
                "automatic correction: step threshold no longer supported"
            }
        })
    }
}
impl std::error::Error for FixtureAutomaticError {
    /// Expose the existing bounded cause without allocating a formatted report.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Configuration { source } | Self::IntentNumeric { source } => Some(source),
            Self::Phase { source } => Some(source),
            Self::Step { source } => Some(source),
            Self::ClockMap { source } => Some(source),
            Self::Prediction { source } => Some(source),
            Self::Disabled
            | Self::NoDecision
            | Self::NoUsefulIntent
            | Self::AmbiguousThreshold
            | Self::CurrentPhysicalUnavailable
            | Self::CurrentPhysicalOpposesIntent
            | Self::CurrentPhysicalBelowIntent
            | Self::StepThresholdNoLongerSupported => None,
        }
    }
}

/// Actual reference result, not an operation or a fresh production vote.
#[must_use = "handle accepted selection or retain the consumed reference refusal"]
pub enum FixtureAutomaticReferenceAdmission {
    /// A genuine reference installed one frozen intent and decision.
    Accepted {
        /// Actual exclusive producer emission.
        emitted_round: NonZeroU64,
        /// Selection retained for that reference.
        selection: FixtureAutomaticSelection,
    },
    /// Producer advancement committed without installing a useful new decision.
    AdmittedNoPlan {
        /// Actual emission, absent when no new estimate occurred.
        emitted_round: Option<NonZeroU64>,
        /// Original refusal; credit is not refunded.
        reason: FixtureAutomaticError,
    },
}

/// Actual common-reference result shared with the manual parent path.
#[expect(
    clippy::large_enum_variant,
    reason = "A fixed 304-byte prepared value keeps reference admission allocation-free and moves original token facts together."
)]
pub(super) enum ReferencePreparation {
    /// The actual producer did not yield useful checked phase input.
    NoPlan {
        /// Actual emission when one occurred.
        emitted_round: Option<NonZeroU64>,
        /// Original owner refusal.
        reason: FixturePhaseError,
    },
    /// All fields came from the same actual admitted token.
    Ready {
        /// Original reference metadata.
        original: FixturePhaseProvenance,
        /// Existing chart-coordinate debt.
        debt: PhaseDebt,
        /// Original statistical deviation.
        deviation: f64,
        /// Immutable original source line.
        line: SourceLine,
        /// Original active cutoff.
        active_deadline: time_domain::ActiveAwakeNs,
        /// Original monotonic cutoff.
        monotonic_deadline: MonotonicNs,
    },
}

/// Explicit private preparation role prevents chart/intent substitution.
pub(super) enum CorrectionDebt {
    /// Preserve manual fixture behavior.
    Chart,
    /// Checked remaining intent, never installed as chart history.
    Intent(PhaseDebt),
}
impl CorrectionDebt {
    /// Select the numerical role without changing either checked value.
    pub(super) const fn resolve(self, chart: PhaseDebt) -> PhaseDebt {
        match self {
            Self::Chart => chart,
            Self::Intent(intent) => intent,
        }
    }
}

/// Immutable original fit and accepted chart, captured only at real intake.
#[derive(Clone, Copy)]
pub(super) struct SourceLine {
    /// Complete original chart, coefficient epoch and numerical errors.
    basis: ControllerBasis,
    /// Original source assertions, independent of later target charts.
    context: FixtureContext,
    /// Original fitted phase at the original projection epoch.
    phase: f64,
    /// Original deterministic phase mean bound.
    phase_error: f64,
    /// Original fitted gradient, never an assimilated frequency mean.
    rate: f64,
    /// Original deterministic gradient mean bound.
    rate_error: f64,
    /// Original projection epoch.
    projected: MonotonicNs,
}
impl SourceLine {
    /// Copy one actual admitted estimate without a public raw constructor.
    pub(super) fn from_estimate(value: &crate::FixtureChartCombinedEstimate<'_, '_, '_>) -> Self {
        Self {
            basis: ControllerBasis::from_chart(value.chart()),
            context: value.source_context(),
            phase: value.phase_seconds(),
            phase_error: value.phase_mean_roundoff_seconds(),
            rate: value.phase_rate_seconds_per_second(),
            rate_error: value.rate_mean_roundoff_seconds_per_second(),
            projected: value.projected_at(),
        }
    }
    /// Evaluate the retained source and independent map within supported domains.
    /// # Errors
    /// Refuse original-source mismatch, expired domains or numerical support.
    fn predict(
        &self,
        map: FixtureControllerClockMap,
        at: MonotonicNs,
    ) -> Result<AutomaticPrediction, FixtureAutomaticError> {
        let original: FixtureChartFrames = self.basis.frames;
        if self.context.frame() != original.source_frame()
            || self.context.generation() != original.source_generation()
            || original.source_frame() != map.basis.frames.source_frame()
            || original.source_generation() != map.basis.frames.source_generation()
            || at < self.basis.domain.start()
            || at > self.basis.domain.end()
            || at < map.reference.monotonic
            || at > map.valid_until
        {
            return Err(FixtureAutomaticError::CurrentPhysicalUnavailable);
        }
        AutomaticPrediction::new(AutomaticPredictionInput {
            projected_phase_seconds: self.phase,
            projected_phase_error_seconds: self.phase_error,
            projected_rate_seconds_per_second: self.rate,
            projected_rate_error_seconds_per_second: self.rate_error,
            projected_at: self.projected,
            accepted_chart_phase_seconds: f64::from_bits(self.basis.coefficients[0]),
            accepted_chart_phase_error_seconds: f64::from_bits(self.basis.coefficients[2]),
            accepted_chart_rate_seconds_per_second: f64::from_bits(self.basis.coefficients[1]),
            accepted_chart_rate_error_seconds_per_second: f64::from_bits(
                self.basis.coefficients[3],
            ),
            accepted_chart_reference: self.basis.domain.common_reference(),
            actual_phase_seconds: map.numbers.phase(),
            actual_phase_error_seconds: map.numbers.phase_error(),
            actual_rate_seconds_per_second: map.numbers.rate(),
            actual_rate_error_seconds_per_second: map.numbers.rate_error(),
            actual_reference: map.reference.monotonic,
            at,
        })
        .map_err(|source| FixtureAutomaticError::Prediction { source })
    }
}

/// Private role wrapper; only actual fresh-reference admission installs intent.
#[derive(Clone, Copy)]
struct PhysicalCorrectionIntent {
    /// Existing unfused numerical accounting in the frozen-intent role.
    debt: PhaseDebt,
}
impl PhysicalCorrectionIntent {
    /// Construct only from the same checked newly admitted physical prediction.
    /// # Errors
    /// Preserve the kernel's supported point/bound admission cause.
    fn from_prediction(value: &AutomaticPrediction) -> Result<Self, FixturePhaseNumericError> {
        PhaseDebt::new(value.physical_seconds(), value.physical_error_seconds())
            .map(|debt| Self { debt })
    }
    /// Account actual aggregate/base delivery and independent actual Step in order.
    /// # Errors
    /// Preserve kernel error/bounds without rewriting intent from source drift.
    fn settle(
        self,
        interval: super::super::FixtureSettledRateInterval,
        baseline: FixturePhaseBaseline,
        step: Option<f64>,
    ) -> Result<Self, FixturePhaseNumericError> {
        let after_rate: PhaseDebt =
            self.debt
                .settled(interval.rate, baseline.rate, interval.span.active_elapsed)?;
        let debt: PhaseDebt = match step {
            Some(actual) => after_rate.stepped(actual)?,
            None => after_rate,
        };
        Ok(Self { debt })
    }
}

/// Frozen issue inputs beside the existing exclusive pending operation.
pub(super) struct AutomaticIssued {
    /// Actual original source statement.
    line: SourceLine,
    /// Exact admitted issue map, held at the issued baseline.
    map: FixtureControllerClockMap,
    /// Checked remaining intent used for this command.
    intent: PhysicalCorrectionIntent,
    /// Independently known issued baseline.
    baseline: FixturePhaseBaseline,
    /// Actual reference emission bound at intake, not caller-supplied credit.
    round: NonZeroU64,
}

/// Sole automatic state; moves through existing continuation exactly once.
pub(super) struct AutomaticState {
    /// Immutable admitted policy.
    profile: FixtureAutomaticCorrectionProfile,
    /// None is unlimited; disabled/exhausted finite windows retain zero.
    remaining: Option<u64>,
    /// Last actual successfully constructed physical reference event.
    last_counted: Option<NonZeroU64>,
    /// Current local decision, never a production mode.
    selection: FixtureAutomaticSelection,
    /// Original source statement retained across chart changes.
    line: Option<SourceLine>,
    /// Known intent retained as history when use is invalidated.
    intent: Option<PhysicalCorrectionIntent>,
    /// Last supported physical prediction and its own epoch.
    prediction: Option<(f64, f64, MonotonicNs)>,
    /// Separate post-consumption diagnostic, without replacing Known facts.
    diagnostic: Option<FixtureAutomaticError>,
    /// No second ordinal; this snapshot follows the actual shared pending slot.
    pub(super) pending: Option<AutomaticIssued>,
}
impl AutomaticState {
    /// Initialize once from admitted policy; continuation never calls this.
    pub(super) fn new(profile: FixtureAutomaticCorrectionProfile) -> Self {
        let remaining: Option<u64> = match profile.window {
            FixtureStepUpdateWindow::Disabled => Some(0),
            FixtureStepUpdateWindow::FirstUpdates(value) => Some(value.get()),
            FixtureStepUpdateWindow::Unlimited => None,
        };
        Self {
            profile,
            remaining,
            last_counted: None,
            selection: FixtureAutomaticSelection::Unavailable,
            line: None,
            intent: None,
            prediction: None,
            diagnostic: None,
            pending: None,
        }
    }
    /// Invalidate use without erasing history, window or first retained failure.
    pub(super) fn invalidate(&mut self) {
        self.selection = FixtureAutomaticSelection::Unavailable;
        self.pending = None;
    }
    /// Copy scalar diagnostics only; no copied state can be imported or resumed.
    pub(super) fn status(&self) -> FixtureAutomaticStatus {
        FixtureAutomaticStatus {
            remaining: self.remaining,
            last_counted: self.last_counted,
            selection: self.selection,
            intent: self
                .intent
                .map(|value| (value.debt.point(), value.debt.error())),
            prediction: self.prediction,
        }
    }
}

/// Scalar historical diagnostics, without custody, source freshness or authority.
#[derive(Clone, Copy)]
pub struct FixtureAutomaticStatus {
    /// Original finite window; None is explicitly unlimited.
    remaining: Option<u64>,
    /// Last actual counted reference emission.
    last_counted: Option<NonZeroU64>,
    /// Local decision only.
    selection: FixtureAutomaticSelection,
    /// Last known finite intent point/error.
    intent: Option<(f64, f64)>,
    /// Last supported prediction point/error and original query epoch.
    prediction: Option<(f64, f64, MonotonicNs)>,
}
impl FixtureAutomaticStatus {
    /// Remaining finite count; None is unlimited, not unknown.
    #[must_use]
    pub const fn remaining_updates(&self) -> Option<u64> {
        self.remaining
    }
    /// Last counted actual emission.
    #[must_use]
    pub const fn last_counted_round(&self) -> Option<NonZeroU64> {
        self.last_counted
    }
    /// Current local selection without production status authority.
    #[must_use]
    pub const fn selection(&self) -> FixtureAutomaticSelection {
        self.selection
    }
    /// Last known intent point, not current physical phase.
    #[must_use]
    pub fn intent_point(&self) -> Option<f64> {
        self.intent.map(|value| value.0)
    }
    /// Separate deterministic intent bound.
    #[must_use]
    pub fn intent_error(&self) -> Option<f64> {
        self.intent.map(|value| value.1)
    }
    /// Last supported prediction at its own epoch.
    #[must_use]
    pub fn predicted_point(&self) -> Option<f64> {
        self.prediction.map(|value| value.0)
    }
    /// Separate numerical/model bound of that prediction.
    #[must_use]
    pub fn predicted_error(&self) -> Option<f64> {
        self.prediction.map(|value| value.1)
    }
    /// Original query epoch; historical values are never relabelled current.
    #[must_use]
    pub fn last_prediction_at(&self) -> Option<MonotonicNs> {
        self.prediction.map(|value| value.2)
    }
}

/// Borrowed automatic operation, distinct from legacy manual proposal views.
/// ```compile_fail
/// #![deny(unused_must_use)]
/// use time_core::FixtureAutomaticProposal;
/// fn forward(value: FixtureAutomaticProposal<'_>) -> FixtureAutomaticProposal<'_> { value }
/// fn discard(value: FixtureAutomaticProposal<'_>) { forward(value); }
/// ```
#[must_use = "handle the selected automatic operation; it is not an acknowledgement"]
pub enum FixtureAutomaticProposal<'view> {
    /// Actual Phase request prepared from remaining intent.
    Phase(FixtureAutomaticPhaseProposal<'view>),
    /// Actual Step request prepared from remaining intent.
    Step(FixtureAutomaticStepProposal<'view>),
}

/// Distinct Phase view; no conversion to a legacy manual proposal is provided.
#[must_use = "retain frozen intent and original deadlines with the Phase request"]
pub struct FixtureAutomaticPhaseProposal<'view> {
    /// Actual command in the shared pending slot.
    issued: &'view Issued,
    /// Original finite deadline budget.
    obligation: &'view Obligation,
    /// Same checked automatic issue snapshot.
    automatic: &'view AutomaticIssued,
}
impl FixtureAutomaticPhaseProposal<'_> {
    /// Actual shared cursor ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.issued.ordinal
    }
    /// Actual source emission that installed the frozen intent.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.automatic.round
    }
    /// Frozen intent used for this command.
    #[must_use]
    pub fn physical_intent_point(&self) -> f64 {
        self.automatic.intent.debt.point()
    }
    /// Separately accumulated intent bound.
    #[must_use]
    pub fn physical_intent_error(&self) -> f64 {
        self.automatic.intent.debt.error()
    }
    /// Original independently tagged issue readings.
    #[must_use]
    pub const fn started(&self) -> FixturePhaseNow {
        self.issued.started
    }
    /// Independently known held baseline, not requested aggregate.
    #[must_use]
    pub const fn baseline(&self) -> FixturePhaseBaseline {
        self.automatic.baseline
    }
    /// Requested transient, never an applied rate.
    #[must_use]
    pub fn requested_transient_rate(&self) -> f64 {
        self.issued.rates.transient_rate()
    }
    /// Requested aggregate, never an applied rate.
    #[must_use]
    pub fn requested_aggregate_rate(&self) -> f64 {
        self.issued.rates.aggregate_rate()
    }
    /// Original active cutoff, never renewed by issue.
    #[must_use]
    pub const fn active_deadline(&self) -> time_domain::ActiveAwakeNs {
        self.obligation.active_deadline
    }
    /// Original monotonic cutoff.
    #[must_use]
    pub const fn monotonic_deadline(&self) -> MonotonicNs {
        self.obligation.monotonic_deadline
    }
}

/// Distinct Step view; requested displacement is not actual delivery.
#[must_use = "retain frozen intent and original deadlines with the Step request"]
pub struct FixtureAutomaticStepProposal<'view> {
    /// Actual Step command in the existing shared slot.
    issued: &'view step::StepIssued,
    /// Same checked automatic issue snapshot.
    automatic: &'view AutomaticIssued,
}
impl FixtureAutomaticStepProposal<'_> {
    /// Actual shared cursor ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> NonZeroU64 {
        self.issued.ordinal
    }
    /// Actual source emission that installed the frozen intent.
    #[must_use]
    pub const fn emitted_round(&self) -> NonZeroU64 {
        self.automatic.round
    }
    /// Frozen intent used for this Step request.
    #[must_use]
    pub fn physical_intent_point(&self) -> f64 {
        self.automatic.intent.debt.point()
    }
    /// Separately accumulated intent bound.
    #[must_use]
    pub fn physical_intent_error(&self) -> f64 {
        self.automatic.intent.debt.error()
    }
    /// Actual requested displacement without clipping.
    #[must_use]
    pub fn requested_displacement(&self) -> f64 {
        self.issued.requested.point()
    }
    /// Original independently tagged issue readings.
    #[must_use]
    pub const fn started(&self) -> FixturePhaseNow {
        self.issued.started
    }
    /// Original active cutoff.
    #[must_use]
    pub const fn active_deadline(&self) -> time_domain::ActiveAwakeNs {
        self.issued.active_deadline
    }
    /// Original monotonic cutoff.
    #[must_use]
    pub const fn monotonic_deadline(&self) -> MonotonicNs {
        self.issued.monotonic_deadline
    }
}

impl<'chart> FixturePhasePlanOwner<'_, 'chart> {
    /// Admit the actual producer once with an independently checked current map.
    /// # Errors
    /// Outer failure preserves producer credit; committed `NoPlan` never refunds it.
    pub fn receive_automatic_reference<'batch, 'entries>(
        &mut self,
        batch: &'batch FixtureChartBatch<'entries, 'chart>,
        strata: &[FixturePrincipalStratum],
        now: FixturePhaseNow,
        map: &FixtureControllerClockMap,
    ) -> Result<FixtureAutomaticReferenceAdmission, FixtureAutomaticError> {
        if self.automatic.is_none() {
            return Err(FixtureAutomaticError::Disabled);
        }
        self.automatic_preflight(now)?;
        let (relation, admitted_map) = self
            .prepare_controller_map(*map, now)
            .map_err(|source| FixtureAutomaticError::ClockMap { source })?;
        let prepared: ReferencePreparation = self
            .prepare_reference(batch, strata, now)
            .map_err(|source| FixtureAutomaticError::Phase { source })?;
        self.clock_relation = Some(relation);
        self.install_automatic_reference(prepared, now, admitted_map)
    }

    /// Construct physical input before committing one eligible-reference event.
    /// # Errors
    /// An unavailable immutable configuration is an internal invariant failure;
    /// all ordinary post-admission refusal remains a consumed `NoPlan` outcome.
    fn install_automatic_reference(
        &mut self,
        prepared: ReferencePreparation,
        now: FixturePhaseNow,
        map: FixtureControllerClockMap,
    ) -> Result<FixtureAutomaticReferenceAdmission, FixtureAutomaticError> {
        let (original, debt, deviation, line, active_deadline, monotonic_deadline): (
            FixturePhaseProvenance,
            PhaseDebt,
            f64,
            SourceLine,
            time_domain::ActiveAwakeNs,
            MonotonicNs,
        ) = match prepared {
            ReferencePreparation::NoPlan {
                emitted_round,
                reason,
            } => {
                return Ok(FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                    emitted_round,
                    reason: FixtureAutomaticError::Phase { source: reason },
                });
            }
            ReferencePreparation::Ready {
                original,
                debt,
                deviation,
                line,
                active_deadline,
                monotonic_deadline,
            } => (
                original,
                debt,
                deviation,
                line,
                active_deadline,
                monotonic_deadline,
            ),
        };
        let prediction: AutomaticPrediction = match line.predict(map, now.monotonic) {
            Ok(value) => value,
            Err(reason) => {
                return Ok(FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                    emitted_round: Some(original.round),
                    reason,
                });
            }
        };
        let intent: PhysicalCorrectionIntent =
            match PhysicalCorrectionIntent::from_prediction(&prediction) {
                Ok(value) => value,
                Err(source) => {
                    return Ok(FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                        emitted_round: Some(original.round),
                        reason: FixtureAutomaticError::Phase {
                            source: FixturePhaseError::Numeric { source },
                        },
                    });
                }
            };
        let state: &mut AutomaticState = self
            .automatic
            .as_mut()
            .ok_or(FixtureAutomaticError::Disabled)?;
        let selection: FixtureAutomaticSelection =
            match state.admit_reference(original.round, line, intent, prediction, now.monotonic) {
                Ok(value) => value,
                Err(reason) => {
                    return Ok(FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                        emitted_round: Some(original.round),
                        reason,
                    });
                }
            };
        if let Err(source) =
            self.install_obligation(debt, deviation, now, active_deadline, monotonic_deadline)
        {
            if let Some(state) = self.automatic.as_mut() {
                state.selection = FixtureAutomaticSelection::Refused;
            }
            return Ok(FixtureAutomaticReferenceAdmission::AdmittedNoPlan {
                emitted_round: Some(original.round),
                reason: FixtureAutomaticError::Phase { source },
            });
        }
        Ok(FixtureAutomaticReferenceAdmission::Accepted {
            emitted_round: original.round,
            selection,
        })
    }

    /// Run common immutable owner guards before inspecting automatic decisions.
    /// # Errors
    /// Preserve retirement, pending-slot, cursor/chart or current-clock causes.
    fn automatic_preflight(&self, now: FixturePhaseNow) -> Result<(), FixtureAutomaticError> {
        self.authority_ready()
            .map_err(|source| FixtureAutomaticError::Phase { source })?;
        if self.issued.is_some() {
            return Err(FixtureAutomaticError::Phase {
                source: FixturePhaseError::OutstandingOperation,
            });
        }
        cursor_mapping(&self.cursor, self.chart())
            .map_err(|source| FixtureAutomaticError::Phase { source })?;
        check_now(self.last_now, &self.cursor, now)
            .map_err(|source| FixtureAutomaticError::Phase { source })
    }

    /// Prepare only the retained branch using remaining frozen intent.
    /// # Errors
    /// Preserve current-input, intent, branch and preparation refusals without
    /// retargeting intent, falling back to another branch or refunding a window.
    pub fn issue_automatic(
        &mut self,
        now: FixturePhaseNow,
        map: &FixtureControllerClockMap,
        permission: FixturePhaseResidualPermission,
    ) -> Result<FixtureAutomaticProposal<'_>, FixtureAutomaticError> {
        self.automatic_preflight(now)?;
        let state: &AutomaticState = self
            .automatic
            .as_ref()
            .ok_or(FixtureAutomaticError::Disabled)?;
        let selection: FixtureAutomaticSelection = state.selection;
        if !matches!(
            selection,
            FixtureAutomaticSelection::Phase | FixtureAutomaticSelection::Step
        ) {
            return Err(FixtureAutomaticError::NoDecision);
        }
        let intent: PhysicalCorrectionIntent =
            state.intent.ok_or(FixtureAutomaticError::NoDecision)?;
        let line: SourceLine = state.line.ok_or(FixtureAutomaticError::NoDecision)?;
        let limits: FixtureStepLimits = state.profile.limits;
        let threshold: f64 = state.profile.threshold;
        let (relation, admitted_map) = self
            .prepare_controller_map(*map, now)
            .map_err(|source| FixtureAutomaticError::ClockMap { source })?;
        self.clock_relation = Some(relation);
        self.last_now = now;
        let prediction: AutomaticPrediction = line.predict(admitted_map, now.monotonic)?;
        if let Some(state) = self.automatic.as_mut() {
            state.prediction = Some((
                prediction.physical_seconds(),
                prediction.physical_error_seconds(),
                now.monotonic,
            ));
            // Only a genuinely new reference replaces the retained first cause.
        }
        useful(
            intent.debt,
            prediction.physical_seconds(),
            prediction.physical_error_seconds(),
        )?;
        if intent.debt.point().abs() > self.profile.phase_cap {
            return Err(FixtureAutomaticError::Phase {
                source: FixturePhaseError::PhaseEnvelope,
            });
        }
        if selection == FixtureAutomaticSelection::Step
            && !matches!(
                threshold_selection(
                    prediction.physical_seconds(),
                    prediction.physical_error_seconds(),
                    threshold
                ),
                Ok(FixtureAutomaticSelection::Step)
            )
        {
            return Err(FixtureAutomaticError::StepThresholdNoLongerSupported);
        }
        match selection {
            FixtureAutomaticSelection::Phase => self
                .prepare_phase(now, permission, CorrectionDebt::Intent(intent.debt))
                .map_err(|source| FixtureAutomaticError::Phase { source })?,
            FixtureAutomaticSelection::Step => self
                .prepare_step(now, permission, limits, CorrectionDebt::Intent(intent.debt))
                .map_err(|source| FixtureAutomaticError::Step { source })?,
            FixtureAutomaticSelection::Unavailable | FixtureAutomaticSelection::Refused => {
                return Err(FixtureAutomaticError::NoDecision);
            }
        }
        self.record_automatic_pending(admitted_map);
        self.automatic_proposal()
    }

    /// Borrow the actual automatic command paired with its existing shared slot.
    /// # Errors
    /// Report a missing private pairing without manufacturing a proposal.
    fn automatic_proposal(&self) -> Result<FixtureAutomaticProposal<'_>, FixtureAutomaticError> {
        let snapshot: &AutomaticIssued = self
            .automatic
            .as_ref()
            .and_then(|state| state.pending.as_ref())
            .ok_or(FixtureAutomaticError::NoDecision)?;
        match self.issued.as_ref() {
            Some(PendingOperation::Phase(issued)) => Ok(FixtureAutomaticProposal::Phase(
                FixtureAutomaticPhaseProposal {
                    issued,
                    obligation: self
                        .obligation
                        .as_ref()
                        .ok_or(FixtureAutomaticError::NoDecision)?,
                    automatic: snapshot,
                },
            )),
            Some(PendingOperation::Step(issued)) => Ok(FixtureAutomaticProposal::Step(
                FixtureAutomaticStepProposal {
                    issued,
                    automatic: snapshot,
                },
            )),
            Some(PendingOperation::Baseline(_)) | None => Err(FixtureAutomaticError::NoDecision),
        }
    }

    /// Snapshot already checked active state beside an about-to-be-installed slot.
    /// This creates no validation, reference/window credit or new authority.
    pub(super) fn record_automatic_pending(&mut self, map: FixtureControllerClockMap) {
        if let Some(state) = self.automatic.as_mut()
            && matches!(
                state.selection,
                FixtureAutomaticSelection::Phase | FixtureAutomaticSelection::Step
            )
            && let (Some(line), Some(intent), Some(round)) =
                (state.line, state.intent, state.last_counted)
        {
            state.pending = Some(AutomaticIssued {
                line,
                map,
                intent,
                baseline: self.baseline,
                round,
            });
        }
    }

    /// Give issued intent to policy classification only; chart history is untouched.
    pub(super) fn automatic_obligation(&self) -> Option<Obligation> {
        let original: Obligation = self.obligation?;
        let issued: &AutomaticIssued = self.automatic.as_ref()?.pending.as_ref()?;
        Some(Obligation {
            debt: issued.intent.debt,
            ..original
        })
    }

    /// Stage one exact affine-clock witness across the complete span without mutation.
    /// The caller commits the returned relation only after cursor consumption.
    /// Out-of-segment prediction is a later diagnostic, not erased Known history.
    /// # Errors
    /// Preserve a known in-segment clock contradiction as a bounded stage code.
    pub(super) fn check_automatic_terminal(
        &self,
        event: FixtureRateSettlement,
        now: FixturePhaseNow,
    ) -> Result<Option<super::ControllerClockRelation>, FixturePhaseError> {
        let Some(issued) = self
            .automatic
            .as_ref()
            .and_then(|state| state.pending.as_ref())
        else {
            return Ok(self.clock_relation);
        };
        let mut map: FixtureControllerClockMap = issued.map;
        let mut relation: Option<super::ControllerClockRelation> = self.clock_relation;
        let points: [Option<FixturePhaseNow>; 2] = match event {
            FixtureRateSettlement::Completed(value) | FixtureRateSettlement::Cancelled(value) => [
                Some(FixturePhaseNow::new(
                    value.context,
                    value.span.active.0,
                    value.span.effective.0,
                )),
                Some(FixturePhaseNow::new(
                    value.context,
                    value.span.active.1,
                    value.span.effective.1,
                )),
            ],
            FixtureRateSettlement::ProvenNoEffect { .. } => [None, Some(now)],
            FixtureRateSettlement::Unknown { .. } => return Ok(self.clock_relation),
        };
        // A valid ending pair cannot certify an inconsistent delayed start.
        // Out-of-segment completion retains Known facts; expired prediction is
        // separately recorded after actual cursor consumption.
        for point in points.into_iter().flatten() {
            if point.monotonic <= map.valid_until {
                // Retain the first derived exact witness in this staged value;
                // independently checking each point loses their relationship.
                map = map
                    .observe(point)
                    .map_err(|_| FixturePhaseError::AutomaticClockRelation)?;
                if let Some(previous) = relation {
                    relation = Some(
                        previous
                            .observe(point, map.numbers.ratio(), map.numbers.ratio_error())
                            .map_err(|_| FixturePhaseError::AutomaticClockRelation)?,
                    );
                }
            }
        }
        Ok(relation)
    }

    /// Account committed known intent first, then retain prediction separately.
    /// Existing receipt/chart consumption has already happened; no error here
    /// refunds a cursor or turns Known delivery into an outer rejection.
    pub(super) fn complete_automatic(
        &mut self,
        event: FixtureRateSettlement,
        observed: Option<FixturePhaseBaseline>,
        _now: FixturePhaseNow,
        step: Option<f64>,
    ) -> Option<Result<PhaseDebt, FixturePhaseError>> {
        let issued: AutomaticIssued = self.automatic.as_mut()?.pending.take()?;
        let interval: super::super::FixtureSettledRateInterval = match event {
            FixtureRateSettlement::Completed(value) | FixtureRateSettlement::Cancelled(value) => {
                value
            }
            FixtureRateSettlement::ProvenNoEffect { .. }
            | FixtureRateSettlement::Unknown { .. } => return None,
        };
        let intent: Result<PhysicalCorrectionIntent, FixturePhaseError> = match observed {
            None => Err(FixturePhaseError::BaselineUnavailable),
            Some(value) if value.rate.to_bits() != issued.baseline.rate.to_bits() => {
                Err(FixturePhaseError::BaselineChanged)
            }
            Some(_) => issued
                .intent
                .settle(interval, issued.baseline, step)
                .map_err(|source| FixturePhaseError::Numeric { source }),
        };
        if let Some(state) = self.automatic.as_mut() {
            match &intent {
                Ok(value) => state.intent = Some(*value),
                Err(error) => {
                    state.selection = FixtureAutomaticSelection::Refused;
                    if state.diagnostic.is_none() {
                        state.diagnostic = intent_failure(error);
                    }
                }
            }
        }
        let endpoint: FixturePhaseNow = FixturePhaseNow::new(
            interval.context,
            interval.span.active.1,
            interval.span.effective.1,
        );
        let predicted: Result<AutomaticPhysicalPrediction, FixtureAutomaticError> = issued
            .map
            .observe(endpoint)
            .map_err(|source| FixtureAutomaticError::ClockMap { source })
            .and_then(|map| issued.line.predict(map, endpoint.monotonic))
            .and_then(|value| {
                value
                    .complete(AutomaticCompletionInput {
                        aggregate_rate_seconds_per_active_second: interval.rate,
                        baseline_rate_seconds_per_active_second: issued.baseline.rate,
                        active_elapsed: interval.span.active_elapsed,
                        actual_step_seconds: step,
                    })
                    .map_err(|source| FixtureAutomaticError::Prediction { source })
            });
        if let Some(state) = self.automatic.as_mut() {
            match predicted {
                Ok(value) => {
                    state.prediction = Some((value.point(), value.error(), endpoint.monotonic));
                }
                Err(error) => {
                    state.prediction = None;
                    if state.diagnostic.is_none() {
                        state.diagnostic = Some(error);
                    }
                }
            }
        }
        Some(intent.map(|value| value.debt))
    }

    /// Copy retained scalar accounting, without fresh authority or custody.
    #[must_use]
    pub fn automatic_status(&self) -> Option<FixtureAutomaticStatus> {
        self.automatic.as_ref().map(AutomaticState::status)
    }

    /// Borrow a post-consumption automatic cause separately from Known effects.
    #[must_use]
    pub fn automatic_prediction_failure(&self) -> Option<&FixtureAutomaticError> {
        self.automatic.as_ref()?.diagnostic.as_ref()
    }
}

impl FixturePhaseRetirement<'_> {
    /// Copy known accounting while its sole continuation remains owned.
    #[must_use]
    pub fn automatic_status(&self) -> Option<FixtureAutomaticStatus> {
        self.continuation
            .as_ref()
            .and_then(|value| value.automatic.as_ref())
            .map(AutomaticState::status)
            .or(self.automatic_history)
    }
    /// Borrow a retained post-consumption cause without erasing actual effects.
    #[must_use]
    pub fn automatic_prediction_failure(&self) -> Option<&FixtureAutomaticError> {
        self.continuation
            .as_ref()?
            .automatic
            .as_ref()?
            .diagnostic
            .as_ref()
    }
}
impl FixturePhaseBlocked<'_> {
    /// Historical accounting only; an unresolved cursor gains no recovery route.
    #[must_use]
    pub fn automatic_status(&self) -> Option<FixtureAutomaticStatus> {
        self.continuation
            .automatic
            .as_ref()
            .map(AutomaticState::status)
    }
    /// Borrow only an earlier retained cause, never a known post-Unknown estimate.
    #[must_use]
    pub fn automatic_prediction_failure(&self) -> Option<&FixtureAutomaticError> {
        self.continuation.automatic.as_ref()?.diagnostic.as_ref()
    }
}

/// Retain only the closed causes produced by the private intent-accounting path.
fn intent_failure(error: &FixturePhaseError) -> Option<FixtureAutomaticError> {
    match error {
        FixturePhaseError::Numeric { source } => {
            Some(FixtureAutomaticError::IntentNumeric { source: *source })
        }
        FixturePhaseError::BaselineUnavailable => Some(FixtureAutomaticError::Phase {
            source: FixturePhaseError::BaselineUnavailable,
        }),
        FixturePhaseError::BaselineChanged => Some(FixtureAutomaticError::Phase {
            source: FixturePhaseError::BaselineChanged,
        }),
        _ => None,
    }
}

/// Apply the R2 nominal-model issue guard without retargeting remaining intent.
/// # Errors
/// Preserve nonuseful intent, unavailable/opposite or shrunken current prediction.
fn useful(intent: PhaseDebt, predicted: f64, error: f64) -> Result<(), FixtureAutomaticError> {
    if intent.point().abs() <= intent.error() {
        return Err(FixtureAutomaticError::NoUsefulIntent);
    }
    if predicted.abs() <= error {
        return Err(FixtureAutomaticError::CurrentPhysicalUnavailable);
    }
    if intent.point().is_sign_positive() != predicted.is_sign_positive() {
        return Err(FixtureAutomaticError::CurrentPhysicalOpposesIntent);
    }
    if intent.point().abs() > predicted.abs() {
        return Err(FixtureAutomaticError::CurrentPhysicalBelowIntent);
    }
    Ok(())
}

/// Compare the entire exact-real absolute point/error interval to the threshold.
/// # Errors
/// Preserve unsupported comparison or threshold overlap without point fallback.
fn threshold_selection(
    point: f64,
    error: f64,
    threshold: f64,
) -> Result<FixtureAutomaticSelection, FixtureAutomaticError> {
    let lower: Ordering = sum_compare(error, threshold, point.abs())
        .ok_or(FixtureAutomaticError::CurrentPhysicalUnavailable)?;
    if lower == Ordering::Less {
        return Ok(FixtureAutomaticSelection::Step);
    }
    let upper: Ordering = sum_compare(point.abs(), error, threshold)
        .ok_or(FixtureAutomaticError::CurrentPhysicalUnavailable)?;
    if upper == Ordering::Greater {
        Err(FixtureAutomaticError::AmbiguousThreshold)
    } else {
        Ok(FixtureAutomaticSelection::Phase)
    }
}

/// Compare exact a+b with c for supported nonnegative normal-or-zero scalars.
/// Only bounded significand arithmetic occurs; no rounded floating sum can move
/// a strict/equality decision. None rejects any unsupported internal input.
fn sum_compare(a: f64, b: f64, c: f64) -> Option<Ordering> {
    if [a, b, c]
        .into_iter()
        .any(|value| !value.is_finite() || value.is_subnormal() || value < 0.0)
    {
        return None;
    }
    let (larger, smaller): (f64, f64) = if a >= b { (a, b) } else { (b, a) };
    if c < larger {
        return Some(Ordering::Greater);
    }
    if c.partial_cmp(&larger) == Some(Ordering::Equal) {
        return Some(if smaller == 0.0 {
            Ordering::Equal
        } else {
            Ordering::Greater
        });
    }
    if smaller == 0.0 {
        return Some(Ordering::Less);
    }
    let (large_sig, large_exp): (u64, i32) = binary_parts(larger)?;
    let (target_sig, target_exp): (u64, i32) = binary_parts(c)?;
    let gap: u64 = if target_exp == large_exp {
        target_sig.checked_sub(large_sig)?
    } else if target_exp == large_exp.checked_add(1)? {
        match target_sig.cmp(&large_sig) {
            Ordering::Greater => return Some(Ordering::Less),
            Ordering::Equal => {
                return Some(if smaller.partial_cmp(&larger) == Some(Ordering::Equal) {
                    Ordering::Equal
                } else {
                    Ordering::Less
                });
            }
            Ordering::Less => target_sig.checked_mul(2)?.checked_sub(large_sig)?,
        }
    } else {
        return Some(Ordering::Less);
    };
    let (small_sig, small_exp): (u64, i32) = binary_parts(smaller)?;
    let shift: i32 = large_exp.checked_sub(small_exp)?;
    let width: i32 = i32::try_from(u64::BITS.checked_sub(gap.leading_zeros())?)
        .ok()?
        .checked_add(shift)?;
    match width.cmp(&53) {
        Ordering::Greater => Some(Ordering::Less),
        Ordering::Less => Some(Ordering::Greater),
        Ordering::Equal => {
            let shifted: u128 = u128::from(gap).checked_shl(u32::try_from(shift).ok()?)?;
            Some(u128::from(small_sig).cmp(&shifted))
        }
    }
}

/// Decode one supported positive normal into its exact significand and exponent.
fn binary_parts(value: f64) -> Option<(u64, i32)> {
    if !value.is_normal() || value <= 0.0 {
        return None;
    }
    let bits: u64 = value.to_bits();
    let exponent: i32 = i32::try_from((bits >> 52) & 0x7ff)
        .ok()?
        .checked_sub(1075)?;
    Some(((bits & 0x000f_ffff_ffff_ffff) | (1_u64 << 52), exponent))
}

impl AutomaticState {
    /// Consume one genuine eligible event, preserving last-update eligibility.
    /// # Errors
    /// Reject stale credit first; threshold refusal retains the consumed debit.
    fn admit_reference(
        &mut self,
        round: NonZeroU64,
        line: SourceLine,
        intent: PhysicalCorrectionIntent,
        prediction: AutomaticPrediction,
        at: MonotonicNs,
    ) -> Result<FixtureAutomaticSelection, FixtureAutomaticError> {
        if self.last_counted.is_some_and(|old| round <= old) {
            return Err(FixtureAutomaticError::Phase {
                source: FixturePhaseError::ValidationInvariant,
            });
        }
        let eligible: bool = self.remaining.is_none_or(|remaining| remaining > 0);
        if let Some(remaining) = self.remaining.as_mut()
            && *remaining > 0
        {
            let next: u64 = remaining
                .checked_sub(1)
                .ok_or(FixtureAutomaticError::Phase {
                    source: FixturePhaseError::ValidationInvariant,
                })?;
            *remaining = next;
        }
        self.last_counted = Some(round);
        self.line = Some(line);
        self.intent = Some(intent);
        self.prediction = Some((
            prediction.physical_seconds(),
            prediction.physical_error_seconds(),
            at,
        ));
        self.diagnostic = None;
        let selection: FixtureAutomaticSelection = if eligible {
            match threshold_selection(
                intent.debt.point(),
                intent.debt.error(),
                self.profile.threshold,
            ) {
                Ok(value) => value,
                Err(reason) => {
                    self.selection = FixtureAutomaticSelection::Refused;
                    return Err(reason);
                }
            }
        } else {
            FixtureAutomaticSelection::Phase
        };
        self.selection = selection;
        Ok(selection)
    }
}

#[cfg(test)]
mod comparison_tests {
    use super::{
        FixtureAutomaticError, FixtureAutomaticSelection, Ordering, sum_compare,
        threshold_selection,
    };

    /// Literal exact-real triples challenge rounded-addition and exponent shortcuts.
    /// # Panics
    /// Reject an incorrect order or failure to refuse an unsupported input.
    #[test]
    fn exact_sum_comparison_keeps_low_bits_and_supported_boundaries() {
        let cases: [(f64, f64, f64, Ordering); 9] = [
            (
                9_007_199_254_740_992.0,
                1.0,
                9_007_199_254_740_992.0,
                Ordering::Greater,
            ),
            (
                9_007_199_254_740_992.0,
                1.0,
                9_007_199_254_740_994.0,
                Ordering::Less,
            ),
            (1.5, 0.5, 2.0, Ordering::Equal),
            (1.5, 0.25, 2.0, Ordering::Less),
            (1.5, 0.75, 2.0, Ordering::Greater),
            (1.0, f64::MIN_POSITIVE, 1.0_f64.next_up(), Ordering::Less),
            (f64::MAX, f64::MAX, f64::MAX, Ordering::Greater),
            (0.0, -0.0, 0.0, Ordering::Equal),
            (0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE, Ordering::Equal),
        ];
        for (a, b, c, expected) in cases {
            assert_eq!(sum_compare(a, b, c), Some(expected));
            assert_eq!(sum_compare(b, a, c), Some(expected));
        }
        assert_eq!(sum_compare(f64::NAN, 0.0, 1.0), None);
        assert_eq!(sum_compare(0.0, f64::from_bits(1), 1.0), None);
        assert_eq!(sum_compare(1.0, -1.0, 1.0), None);
    }

    /// Upper equality belongs to Phase; lower equality does not authorize Step.
    /// # Panics
    /// Reject a point-only decision or a rounded endpoint substituted for enclosure.
    #[test]
    fn entire_enclosure_threshold_equalities_and_neighbors_are_distinct() {
        let eighth: f64 = 1.0 / 8.0;
        assert!(matches!(
            threshold_selection(eighth, eighth, 1.0 / 4.0),
            Ok(FixtureAutomaticSelection::Phase)
        ));
        assert!(matches!(
            threshold_selection(eighth, eighth.next_up(), 1.0 / 4.0),
            Err(FixtureAutomaticError::AmbiguousThreshold)
        ));
        assert!(matches!(
            threshold_selection(3.0 / 8.0, eighth, 1.0 / 4.0),
            Err(FixtureAutomaticError::AmbiguousThreshold)
        ));
        assert!(matches!(
            threshold_selection(3.0 / 8.0, eighth.next_down(), 1.0 / 4.0),
            Ok(FixtureAutomaticSelection::Step)
        ));
    }
}
