// SPDX-License-Identifier: GPL-2.0-only
//! Conditional automatic-selector predictions and outward numerical bounds.
//!
//! Authored by David Osipov with AI assistance, 5 December 2026. The owner
//! supplies the original fit/chart and a current independently referenced actual
//! map. This leaf evaluates R2's unfused equations without source, frame, domain,
//! freshness, effect or correction-intent authority. All work/storage are fixed
//! scalar scratch, with no success-path allocation, mutation, ambient read or external
//! effect. Failed mandatory validation may allocate a bounded temporary report.

use garde::Validate;
use time_domain::{ActiveAwakeDurationNs, MonotonicNs};

use super::{
    AffineCandidate, FixtureChartError, FixtureChartStep, NANOSECONDS_PER_SECOND,
    coefficient_addition_error, displacement_bounds, divide_up, elapsed, multiply_up,
    settled_rate_coefficients, sum_two_up, value_arithmetic,
};
use crate::regression::chart::{FixtureChartField, bound_rule, scalar_issue, signed_rule};

/// Raw mathematical inputs without source, frame, domain or lifetime authority.
///
/// Errors are absolute nonnegative bounds in their corresponding field's units.
/// Points/errors must be normal finite values or signed zero. The owner binds
/// the original source/chart, current actual map and all epoch relationships.
#[derive(Clone, Copy)]
pub(crate) struct AutomaticPredictionInput {
    /// Original fitted phase Pc in seconds at Mp.
    pub(crate) projected_phase_seconds: f64,
    /// Original numerical mean error on Pc, distinct from source statistics.
    pub(crate) projected_phase_error_seconds: f64,
    /// Original combined fitted gradient mc per monotonic second.
    pub(crate) projected_rate_seconds_per_second: f64,
    /// Absolute numerical bound on mc.
    pub(crate) projected_rate_error_seconds_per_second: f64,
    /// Original projection epoch Mp.
    pub(crate) projected_at: MonotonicNs,
    /// Accepted chart displacement D0 at its coefficient reference.
    pub(crate) accepted_chart_phase_seconds: f64,
    /// Absolute inherited bound on D0.
    pub(crate) accepted_chart_phase_error_seconds: f64,
    /// Accepted chart slope c0 per monotonic second.
    pub(crate) accepted_chart_rate_seconds_per_second: f64,
    /// Absolute inherited bound on c0.
    pub(crate) accepted_chart_rate_error_seconds_per_second: f64,
    /// Accepted chart coefficient epoch Mc, independent of Mp.
    pub(crate) accepted_chart_reference: MonotonicNs,
    /// Baseline-held actual displacement Cold0 at the map reference.
    pub(crate) actual_phase_seconds: f64,
    /// Absolute inherited bound on Cold0.
    pub(crate) actual_phase_error_seconds: f64,
    /// Baseline-held actual gradient k per monotonic second.
    pub(crate) actual_rate_seconds_per_second: f64,
    /// Absolute inherited bound on k.
    pub(crate) actual_rate_error_seconds_per_second: f64,
    /// Actual coefficient epoch Mr, independent of Mp and Mc.
    pub(crate) actual_reference: MonotonicNs,
    /// Decision, issue or actual completion epoch at which to evaluate the lines.
    pub(crate) at: MonotonicNs,
}

impl AutomaticPredictionInput {
    /// Delegate all raw scalar/error groups to existing mandatory Garde admission.
    /// Typed epochs retain their owner; each signed delta is checked by `elapsed`.
    /// # Errors
    /// Preserve projected, accepted-chart then actual-map scalar rejection order.
    fn admit(&self) -> Result<(), FixtureChartError> {
        AffineCandidate {
            phase: self.projected_phase_seconds,
            rate: self.projected_rate_seconds_per_second,
            phase_error: self.projected_phase_error_seconds,
            rate_error: self.projected_rate_error_seconds_per_second,
        }
        .admit()?;
        AffineCandidate {
            phase: self.accepted_chart_phase_seconds,
            rate: self.accepted_chart_rate_seconds_per_second,
            phase_error: self.accepted_chart_phase_error_seconds,
            rate_error: self.accepted_chart_rate_error_seconds_per_second,
        }
        .admit()?;
        AffineCandidate {
            phase: self.actual_phase_seconds,
            rate: self.actual_rate_seconds_per_second,
            phase_error: self.actual_phase_error_seconds,
            rate_error: self.actual_rate_error_seconds_per_second,
        }
        .admit()
    }
}

/// One admitted nominal point and numerical/model bound, without authority.
#[derive(Clone, Copy, Validate)]
#[must_use = "retain the predicted point with its separate error and owner guards"]
pub(crate) struct AutomaticPhysicalPrediction {
    /// Supported predicted seconds, never an unchecked intent constructor.
    #[garde(custom(signed_rule))]
    point: f64,
    /// Supported nonnegative error on the corresponding ideal equation.
    #[garde(custom(bound_rule))]
    error: f64,
}

impl AutomaticPhysicalPrediction {
    /// Validate every transformed point/bound before publication.
    /// # Errors
    /// Reject unsupported point/bound or mandatory Garde disagreement.
    fn new(point: f64, error: f64) -> Result<Self, FixtureChartError> {
        let raw: Self = Self { point, error };
        let validated: Result<(), garde::Report> = raw.validate();
        check_scalar(point, FixtureChartField::Displacement)?;
        check_scalar(error, FixtureChartField::PhaseCoefficientRoundoff)?;
        validated.map_err(|_| FixtureChartError::ValidationInvariant)?;
        Ok(raw)
    }

    /// Inspect the admitted point without granting current permission.
    #[must_use]
    pub(crate) const fn point(&self) -> f64 {
        self.point
    }

    /// Inspect its absolute bound, distinct from physical/statistical accuracy.
    #[must_use]
    pub(crate) const fn error(&self) -> f64 {
        self.error
    }
}

/// Original-source, baseline-held actual and source-minus-actual predictions.
/// Immutable copies preserve mathematical results, never map freshness.
#[derive(Clone, Copy)]
#[must_use = "prediction remains conditional on original inputs and current owner guards"]
pub(crate) struct AutomaticPrediction {
    /// Source in its original source-clock basis, not current chart debt.
    #[cfg(test)]
    source: AutomaticPhysicalPrediction,
    /// Baseline-held actual line before the newly acknowledged contribution.
    #[cfg(test)]
    actual: AutomaticPhysicalPrediction,
    /// Their separately rounded difference with both operand bounds.
    physical: AutomaticPhysicalPrediction,
}

impl AutomaticPrediction {
    /// Evaluate Pc+mc*dtP, D0+c0*dtD, their sum, Cold0+k*dtC, then their difference.
    ///
    /// Every primitive is a separate checked RN operation. Signed exact integer
    /// nanosecond deltas precede the inclusive 2^53 conversion guard. No equal
    /// chart/actual clock, common coefficient epoch or unit ratio is assumed.
    /// # Errors
    /// Reject unsupported raw input, delta, intermediate, bound or transformed
    /// output without partial output or changes to the inputs.
    pub(crate) fn new(input: AutomaticPredictionInput) -> Result<Self, FixtureChartError> {
        input.admit()?;
        let projected: AutomaticPhysicalPrediction = affine(
            input.projected_phase_seconds,
            input.projected_phase_error_seconds,
            input.projected_rate_seconds_per_second,
            input.projected_rate_error_seconds_per_second,
            input.at,
            input.projected_at,
        )?;
        let chart: AutomaticPhysicalPrediction = affine(
            input.accepted_chart_phase_seconds,
            input.accepted_chart_phase_error_seconds,
            input.accepted_chart_rate_seconds_per_second,
            input.accepted_chart_rate_error_seconds_per_second,
            input.at,
            input.accepted_chart_reference,
        )?;
        let source: AutomaticPhysicalPrediction = add(projected, chart)?;
        let actual: AutomaticPhysicalPrediction = affine(
            input.actual_phase_seconds,
            input.actual_phase_error_seconds,
            input.actual_rate_seconds_per_second,
            input.actual_rate_error_seconds_per_second,
            input.at,
            input.actual_reference,
        )?;
        let physical: AutomaticPhysicalPrediction = subtract(source, actual)?;
        Ok(Self {
            #[cfg(test)]
            source,
            #[cfg(test)]
            actual,
            physical,
        })
    }

    /// Source prediction at the supplied epoch, without new source credit.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn source_seconds(&self) -> f64 {
        self.source.point
    }

    /// Complete propagated source numerical/model error in seconds.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn source_error_seconds(&self) -> f64 {
        self.source.error
    }

    /// Baseline-held actual-clock prediction at the supplied epoch.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn actual_seconds(&self) -> f64 {
        self.actual.point
    }

    /// Complete propagated actual-map numerical/model error in seconds.
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn actual_error_seconds(&self) -> f64 {
        self.actual.error
    }

    /// Current predicted physical phase, never a replacement intent balance.
    #[must_use]
    pub(crate) const fn physical_seconds(&self) -> f64 {
        self.physical.point
    }

    /// Bound on the prediction, not a physical-clock accuracy claim.
    #[must_use]
    pub(crate) const fn physical_error_seconds(&self) -> f64 {
        self.physical.error
    }

    /// Account known delivery against a prediction evaluated at the receipt end.
    ///
    /// The parent admits the exact receipt endpoint and original issued source,
    /// map and baseline. Compute RN(RN(physical-RN(r*s))+RN(b0*s)), then separately
    /// subtract an actual Step. Equal rates and Some(0) preserve this order and
    /// every bound. Only the existing `PhaseDebt` owner accounts intent/chart debt.
    /// # Errors
    /// Preserve raw scalar, duration/product, subtraction/addition or Step failure
    /// without consuming receipts or changing this original prediction.
    pub(crate) fn complete(
        &self,
        input: AutomaticCompletionInput,
    ) -> Result<AutomaticPhysicalPrediction, FixtureChartError> {
        input.admit()?;
        let aggregate: AffineCandidate = settled_rate_coefficients(
            input.aggregate_rate_seconds_per_active_second,
            input.active_elapsed,
        )?;
        aggregate.admit()?;
        let baseline: AffineCandidate = settled_rate_coefficients(
            input.baseline_rate_seconds_per_active_second,
            input.active_elapsed,
        )?;
        baseline.admit()?;
        let delivered: AutomaticPhysicalPrediction =
            AutomaticPhysicalPrediction::new(aggregate.phase, aggregate.phase_error)?;
        let restored: AutomaticPhysicalPrediction =
            AutomaticPhysicalPrediction::new(baseline.phase, baseline.phase_error)?;
        let reduced: AutomaticPhysicalPrediction = subtract(self.physical, delivered)?;
        let after_rate: AutomaticPhysicalPrediction = add(reduced, restored)?;
        match input.actual_step_seconds {
            Some(step) => subtract(after_rate, AutomaticPhysicalPrediction::new(step, 0.0)?),
            None => Ok(after_rate),
        }
    }
}

/// Raw known-completion mathematical inputs, without receipt/effect authority.
#[derive(Clone, Copy)]
pub(crate) struct AutomaticCompletionInput {
    /// Actual acknowledged aggregate rate, never the requested command.
    pub(crate) aggregate_rate_seconds_per_active_second: f64,
    /// Known held baseline in the same active-clock units and span.
    pub(crate) baseline_rate_seconds_per_active_second: f64,
    /// Actual new delivered active duration, admitted by the receipt owner.
    pub(crate) active_elapsed: ActiveAwakeDurationNs,
    /// Independent actual Step; Some(0) remains a known Step operation.
    pub(crate) actual_step_seconds: Option<f64>,
}

impl AutomaticCompletionInput {
    /// Apply shared mandatory Garde admission before any completion arithmetic.
    /// # Errors
    /// Reject unsupported baseline/aggregate or optional actual Step scalars.
    fn admit(&self) -> Result<(), FixtureChartError> {
        // Both operands are rates; preserve that role in bounded diagnostics.
        AffineCandidate {
            phase: 0.0,
            rate: self.baseline_rate_seconds_per_active_second,
            phase_error: 0.0,
            rate_error: 0.0,
        }
        .admit()?;
        AffineCandidate {
            phase: 0.0,
            rate: self.aggregate_rate_seconds_per_active_second,
            phase_error: 0.0,
            rate_error: 0.0,
        }
        .admit()?;
        if let Some(step) = self.actual_step_seconds {
            AffineCandidate {
                phase: step,
                rate: 0.0,
                phase_error: 0.0,
                rate_error: 0.0,
            }
            .admit()?;
        }
        Ok(())
    }
}

/// Preserve the shared bounded scalar cause instead of a raw validation report.
/// # Errors
/// Return finite/subnormal/sign refusal for the stated closed scalar role.
fn check_scalar(value: f64, field: FixtureChartField) -> Result<(), FixtureChartError> {
    match scalar_issue(value, field) {
        Some(issue) => Err(FixtureChartError::InvalidScalar { field, issue }),
        None => Ok(()),
    }
}

/// Enclose stored-coefficient arithmetic plus `e_phase + abs(exact dt) * e_rate`.
/// The outward exact-delta quotient avoids treating rounded seconds as an epoch.
/// # Errors
/// Reject delta conversion, multiply/add, bound exhaustion or output admission.
fn affine(
    phase: f64,
    phase_error: f64,
    rate: f64,
    rate_error: f64,
    at: MonotonicNs,
    reference: MonotonicNs,
) -> Result<AutomaticPhysicalPrediction, FixtureChartError> {
    let delta: super::Elapsed = elapsed(at, reference)?;
    let shift: f64 = value_arithmetic(rate, delta.seconds, FixtureChartStep::RateTimesElapsed)?;
    let point: f64 = value_arithmetic(phase, shift, FixtureChartStep::Displacement)?;
    let arithmetic_error: super::DisplacementBounds = displacement_bounds(&delta, phase, rate)?;
    let duration_upper: f64 = divide_up(delta.nanoseconds, NANOSECONDS_PER_SECOND)?;
    let inherited_error: f64 = sum_two_up(phase_error, multiply_up(duration_upper, rate_error)?)?;
    let error: f64 = sum_two_up(arithmetic_error.error, inherited_error)?;
    AutomaticPhysicalPrediction::new(point, error)
}

/// Separately rounded addition retaining both admitted operand bounds.
/// # Errors
/// Preserve primitive, outward-bound or transformed-output failure atomically.
fn add(
    left: AutomaticPhysicalPrediction,
    right: AutomaticPhysicalPrediction,
) -> Result<AutomaticPhysicalPrediction, FixtureChartError> {
    let point: f64 = value_arithmetic(
        left.point,
        right.point,
        FixtureChartStep::ComposeDisplacement,
    )?;
    let error: f64 = coefficient_addition_error(left.point, left.error, right.point, right.error)?;
    AutomaticPhysicalPrediction::new(point, error)
}

/// Separately rounded subtraction; its bound uses exact right-operand negation.
/// # Errors
/// Preserve primitive, outward-bound or transformed-output failure atomically.
fn subtract(
    left: AutomaticPhysicalPrediction,
    right: AutomaticPhysicalPrediction,
) -> Result<AutomaticPhysicalPrediction, FixtureChartError> {
    let point: f64 = value_arithmetic(left.point, right.point, FixtureChartStep::TrackingPhase)?;
    let error: f64 = coefficient_addition_error(left.point, left.error, -right.point, right.error)?;
    AutomaticPhysicalPrediction::new(point, error)
}

#[cfg(test)]
#[path = "../../../../tests/private/automatic_numeric.rs"]
mod tests;
