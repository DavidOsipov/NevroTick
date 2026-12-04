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
mod tests {
    use time_domain::ActiveAwakeNs;

    use super::{
        AutomaticCompletionInput, AutomaticPhysicalPrediction, AutomaticPrediction,
        AutomaticPredictionInput, FixtureChartError, FixtureChartField, MonotonicNs,
    };

    /// The independently referenced lines deliberately use three distinct epochs.
    fn input() -> AutomaticPredictionInput {
        AutomaticPredictionInput {
            projected_phase_seconds: 0.5,
            projected_phase_error_seconds: 0.0,
            projected_rate_seconds_per_second: 1.0 / 64.0,
            projected_rate_error_seconds_per_second: 0.0,
            projected_at: MonotonicNs::new(2_000_000_000),
            accepted_chart_phase_seconds: 1.0 / 8.0,
            accepted_chart_phase_error_seconds: 0.0,
            accepted_chart_rate_seconds_per_second: 1.0 / 128.0,
            accepted_chart_rate_error_seconds_per_second: 0.0,
            accepted_chart_reference: MonotonicNs::new(4_000_000_000),
            actual_phase_seconds: 1.0 / 4.0,
            actual_phase_error_seconds: 0.0,
            actual_rate_seconds_per_second: 1.0 / 32.0,
            actual_rate_error_seconds_per_second: 0.0,
            actual_reference: MonotonicNs::new(6_000_000_000),
            at: MonotonicNs::new(8_000_000_000),
        }
    }

    /// Root's source/actual model has nonunit active/monotonic ratio 1/2.
    fn drift_input(rate: f64) -> AutomaticPredictionInput {
        let mut raw: AutomaticPredictionInput = input();
        raw.projected_phase_seconds = 5.0 / 8.0;
        raw.projected_rate_seconds_per_second = rate;
        raw.projected_at = MonotonicNs::new(0);
        raw.accepted_chart_phase_seconds = 0.0;
        raw.accepted_chart_rate_seconds_per_second = 0.0;
        raw.accepted_chart_reference = MonotonicNs::new(0);
        raw.actual_reference = MonotonicNs::new(0);
        raw.at = MonotonicNs::new(2_000_000_000);
        raw
    }

    /// A known span uses the real active-time constructor.
    /// # Errors
    /// Preserve the duration owner's bounded cause.
    fn completion(
        aggregate: f64,
        baseline: f64,
        step: Option<f64>,
    ) -> Result<AutomaticCompletionInput, FixtureChartError> {
        Ok(AutomaticCompletionInput {
            aggregate_rate_seconds_per_active_second: aggregate,
            baseline_rate_seconds_per_active_second: baseline,
            active_elapsed: ActiveAwakeNs::new(1_000_000_000)
                .duration_since(ActiveAwakeNs::new(0))
                .map_err(|source| FixtureChartError::Domain { source })?,
            actual_step_seconds: step,
        })
    }

    /// Analytic unequal epochs give source 3/4, actual 5/16, physical 7/16.
    /// # Errors
    /// Preserve unexpected numerical rejection.
    /// # Panics
    /// Detect epoch substitution, slope omission, wrong sign or erased error.
    #[test]
    fn unequal_epochs_clocks_and_signed_deltas_keep_their_meaning() -> Result<(), FixtureChartError>
    {
        let result: AutomaticPrediction = AutomaticPrediction::new(input())?;
        assert_eq!(result.source_seconds(), 3.0 / 4.0);
        assert_eq!(result.actual_seconds(), 5.0 / 16.0);
        assert_eq!(result.physical_seconds(), 7.0 / 16.0);
        assert!(result.source_error_seconds() > 0.0);
        assert!(result.actual_error_seconds() > 0.0);
        assert!(result.physical_error_seconds() > result.source_error_seconds());
        let mut earlier: AutomaticPredictionInput = input();
        earlier.at = MonotonicNs::new(1_000_000_000);
        let negative_deltas: AutomaticPrediction = AutomaticPrediction::new(earlier)?;
        assert_eq!(negative_deltas.source_seconds(), 75.0 / 128.0);
        assert_eq!(negative_deltas.actual_seconds(), 3.0 / 32.0);
        assert_eq!(negative_deltas.physical_seconds(), 63.0 / 128.0);
        Ok(())
    }

    /// All six inherited fit/chart/map errors enter the physical bound.
    /// # Errors
    /// Preserve unexpected bounded-input rejection.
    /// # Panics
    /// Detect omitting any original error or replacing it with a zero radius.
    #[test]
    fn original_fit_chart_and_actual_errors_all_propagate() -> Result<(), FixtureChartError> {
        let mut raw: AutomaticPredictionInput = input();
        raw.projected_phase_error_seconds = 1.0 / 1024.0;
        raw.projected_rate_error_seconds_per_second = 1.0 / 2048.0;
        raw.accepted_chart_phase_error_seconds = 1.0 / 4096.0;
        raw.accepted_chart_rate_error_seconds_per_second = 1.0 / 8192.0;
        raw.actual_phase_error_seconds = 1.0 / 16_384.0;
        raw.actual_rate_error_seconds_per_second = 1.0 / 32_768.0;
        let result: AutomaticPrediction = AutomaticPrediction::new(raw)?;
        assert!(result.source_error_seconds() >= 19.0 / 4096.0);
        assert!(result.actual_error_seconds() >= 1.0 / 8192.0);
        assert!(result.physical_error_seconds() >= 39.0 / 8192.0);
        assert!(result.physical_error_seconds() < 1.0 / 128.0);
        Ok(())
    }

    /// Current physical prediction follows source evolution, not spent intent.
    /// # Errors
    /// Preserve prediction/completion arithmetic rejection.
    /// # Panics
    /// Detect omitted drift, baseline or actual-Step terms.
    #[test]
    fn known_phase_and_step_predictions_match_independent_dyadic_oracles()
    -> Result<(), FixtureChartError> {
        let fixed: AutomaticPrediction = AutomaticPrediction::new(drift_input(0.0))?;
        let fixed_end: AutomaticPhysicalPrediction =
            fixed.complete(completion(7.0 / 16.0, 1.0 / 16.0, None)?)?;
        assert_eq!(fixed_end.point(), -1.0 / 16.0);
        let drift: AutomaticPrediction = AutomaticPrediction::new(drift_input(1.0 / 128.0))?;
        let full: AutomaticPhysicalPrediction =
            drift.complete(completion(7.0 / 16.0, 1.0 / 16.0, None)?)?;
        let partial: AutomaticPhysicalPrediction =
            drift.complete(completion(1.0 / 4.0, 1.0 / 16.0, None)?)?;
        let step: AutomaticPhysicalPrediction =
            drift.complete(completion(1.0 / 16.0, 1.0 / 16.0, Some(1.0 / 8.0))?)?;
        assert_eq!(full.point(), -3.0 / 64.0);
        assert_eq!(partial.point(), 9.0 / 64.0);
        assert_eq!(step.point(), 13.0 / 64.0);
        assert!(full.error() > drift.physical_error_seconds());
        assert!(step.error() > drift.physical_error_seconds());
        let crossed: AutomaticPrediction = AutomaticPrediction::new(drift_input(-1.0 / 8.0))?;
        assert_eq!(
            crossed
                .complete(completion(1.0 / 4.0, 1.0 / 16.0, None)?)?
                .point(),
            -1.0 / 8.0
        );
        Ok(())
    }

    /// Equal rates cannot cancel across separately rounded subtraction/addition.
    /// # Errors
    /// Preserve supported prediction/completion rejection.
    /// # Panics
    /// Detect fused net-rate accounting or omitted Step subtraction.
    #[test]
    fn equal_rates_keep_nonfused_rounding_and_independent_step() -> Result<(), FixtureChartError> {
        let mut raw: AutomaticPredictionInput = drift_input(0.0);
        raw.projected_phase_seconds = f64::from_bits(0x3c70_0000_0000_0000);
        raw.actual_phase_seconds = 0.0;
        raw.actual_rate_seconds_per_second = 0.0;
        let prediction: AutomaticPrediction = AutomaticPrediction::new(raw)?;
        let no_step: AutomaticPhysicalPrediction =
            prediction.complete(completion(0.5, 0.5, None)?)?;
        let step: AutomaticPhysicalPrediction = prediction.complete(completion(
            0.5,
            0.5,
            Some(f64::from_bits(0x3c60_0000_0000_0000)),
        )?)?;
        assert_eq!(
            prediction.physical_seconds().to_bits(),
            0x3c70_0000_0000_0000
        );
        assert_eq!(no_step.point(), 0.0);
        assert_eq!(step.point().to_bits(), 0xbc60_0000_0000_0000);
        assert!(no_step.error() >= f64::from_bits(0x3c70_0000_0000_0000));
        Ok(())
    }

    /// Source reduction can lose an exact-real unit without losing its enclosure.
    /// # Errors
    /// Preserve a legal cancellation rejection.
    /// # Panics
    /// Detect reassociation or failure to bound its exact-real gap.
    #[test]
    fn source_line_cancellation_preserves_order_and_error() -> Result<(), FixtureChartError> {
        let mut raw: AutomaticPredictionInput = drift_input(0.0);
        raw.projected_phase_seconds = 9_007_199_254_740_992.0;
        raw.projected_rate_seconds_per_second = 1.0;
        raw.accepted_chart_phase_seconds = -9_007_199_254_740_992.0;
        raw.actual_phase_seconds = 0.0;
        raw.actual_rate_seconds_per_second = 0.0;
        raw.at = MonotonicNs::new(1_000_000_000);
        let result: AutomaticPrediction = AutomaticPrediction::new(raw)?;
        assert_eq!(result.physical_seconds(), 0.0);
        assert!(result.physical_error_seconds() >= 1.0);
        assert!(result.physical_error_seconds() < 16.0);
        Ok(())
    }

    /// Invalid raw/transformed fields reach unavoidable shared admission.
    /// # Errors
    /// Preserve valid-neighbor rejection instead of manufacturing a result.
    /// # Panics
    /// Detect nonfinite/subnormal acceptance or negative inherited bounds.
    #[test]
    fn raw_and_completion_admission_refuse_invalid_scalars() -> Result<(), FixtureChartError> {
        use crate::regression::chart::FixtureChartIssue;
        /// Observe the exact scalar cause; unrelated failure cannot pass.
        /// # Panics
        /// Reject success or a different field/property.
        fn rejected<T>(
            value: Result<T, FixtureChartError>,
            field: FixtureChartField,
            issue: FixtureChartIssue,
        ) {
            assert_eq!(
                value.err(),
                Some(FixtureChartError::InvalidScalar { field, issue })
            );
        }
        let mut raw: AutomaticPredictionInput = input();
        raw.projected_phase_seconds = f64::NAN;
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::Displacement,
            FixtureChartIssue::NonFinite,
        );
        raw = input();
        raw.accepted_chart_rate_seconds_per_second = f64::INFINITY;
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::Rate,
            FixtureChartIssue::NonFinite,
        );
        raw = input();
        raw.actual_phase_seconds = f64::from_bits(1);
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::Displacement,
            FixtureChartIssue::Subnormal,
        );
        raw = input();
        raw.projected_rate_error_seconds_per_second = -1.0;
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::RateCoefficientRoundoff,
            FixtureChartIssue::Negative,
        );
        raw = input();
        raw.accepted_chart_phase_error_seconds = f64::from_bits(1);
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::PhaseCoefficientRoundoff,
            FixtureChartIssue::Subnormal,
        );
        raw = input();
        raw.actual_rate_error_seconds_per_second = f64::NAN;
        rejected(
            AutomaticPrediction::new(raw),
            FixtureChartField::RateCoefficientRoundoff,
            FixtureChartIssue::NonFinite,
        );
        let prediction: AutomaticPrediction = AutomaticPrediction::new(input())?;
        rejected(
            prediction.complete(completion(f64::NAN, 0.0, None)?),
            FixtureChartField::Rate,
            FixtureChartIssue::NonFinite,
        );
        rejected(
            prediction.complete(completion(0.0, f64::NEG_INFINITY, None)?),
            FixtureChartField::Rate,
            FixtureChartIssue::NonFinite,
        );
        rejected(
            prediction.complete(completion(0.0, 0.0, Some(f64::from_bits(1)))?),
            FixtureChartField::Displacement,
            FixtureChartIssue::Subnormal,
        );
        rejected(
            AutomaticPhysicalPrediction::new(0.0, -1.0),
            FixtureChartField::PhaseCoefficientRoundoff,
            FixtureChartIssue::Negative,
        );
        rejected(
            AutomaticPhysicalPrediction::new(f64::INFINITY, 0.0),
            FixtureChartField::Displacement,
            FixtureChartIssue::NonFinite,
        );
        Ok(())
    }

    /// Admission converts exact relative deltas, never absolute timestamps.
    /// # Errors
    /// Preserve unexpected valid-boundary rejection.
    /// # Panics
    /// Detect accepting a one-over delta or rejecting supported near-u64 epochs.
    #[test]
    fn exact_delta_limit_and_large_absolute_epochs_are_distinct() -> Result<(), FixtureChartError> {
        let mut raw: AutomaticPredictionInput = drift_input(0.0);
        raw.actual_rate_seconds_per_second = 0.0;
        raw.at = MonotonicNs::new(9_007_199_254_740_992);
        assert_eq!(AutomaticPrediction::new(raw)?.physical_seconds(), 3.0 / 8.0);
        raw.at = MonotonicNs::new(9_007_199_254_740_993);
        assert!(matches!(
            AutomaticPrediction::new(raw),
            Err(FixtureChartError::Normalization { .. })
        ));
        raw.at = MonotonicNs::new(u64::MAX);
        raw.projected_at = MonotonicNs::new(u64::MAX - 2_000_000_000);
        raw.accepted_chart_reference = raw.projected_at;
        raw.actual_reference = raw.projected_at;
        assert_eq!(AutomaticPrediction::new(raw)?.physical_seconds(), 3.0 / 8.0);
        Ok(())
    }

    /// Finite operands still require supported intermediates and finite bounds.
    /// # Errors
    /// Preserve valid neighboring construction failure.
    /// # Panics
    /// Detect overflow/subnormal results or loss of bound-exhaustion refusal.
    #[test]
    fn intermediate_overflow_underflow_and_bound_exhaustion_refuse() -> Result<(), FixtureChartError>
    {
        let mut raw: AutomaticPredictionInput = drift_input(0.0);
        raw.projected_phase_seconds = f64::MAX / 2.0;
        raw.projected_rate_seconds_per_second = f64::MAX / 2.0;
        assert!(matches!(
            AutomaticPrediction::new(raw),
            Err(FixtureChartError::Arithmetic { .. })
        ));
        raw = drift_input(f64::MIN_POSITIVE);
        raw.projected_phase_seconds = 0.0;
        raw.actual_phase_seconds = 0.0;
        raw.actual_rate_seconds_per_second = 0.0;
        raw.at = MonotonicNs::new(500_000_000);
        assert!(matches!(
            AutomaticPrediction::new(raw),
            Err(FixtureChartError::Arithmetic { .. })
        ));
        raw.at = MonotonicNs::new(1_000_000_000);
        assert_eq!(
            AutomaticPrediction::new(raw)?.physical_seconds(),
            f64::MIN_POSITIVE
        );
        raw = drift_input(0.0);
        raw.projected_phase_seconds = f64::MAX;
        raw.accepted_chart_phase_seconds = -f64::MAX;
        assert!(matches!(
            AutomaticPrediction::new(raw),
            Err(FixtureChartError::Bound { .. })
        ));
        raw.projected_phase_seconds = f64::MAX / 4.0;
        raw.accepted_chart_phase_seconds = -f64::MAX / 4.0;
        raw.actual_phase_seconds = 0.0;
        raw.actual_rate_seconds_per_second = 0.0;
        assert_eq!(AutomaticPrediction::new(raw)?.physical_seconds(), 0.0);
        Ok(())
    }
}
