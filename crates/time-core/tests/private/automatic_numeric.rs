// SPDX-License-Identifier: GPL-2.0-only
// Existing private test module extracted without changing its module identity.
use time_domain::ActiveAwakeNs;

use super::{
    AutomaticCompletionInput, AutomaticPhysicalPrediction, AutomaticPrediction,
    AutomaticPredictionInput, FixtureChartError, FixtureChartField, MonotonicNs,
};

/// Independent absolute error ceiling for the literal completion fixtures below.
///
/// Inherited errors are zero, |elapsed seconds| <= 2, |phase| <= 1 and
/// |rate| <= 1/2; every intermediate point has magnitude <= 1. Budget four
/// binary64 epsilons per affine evaluation and two per point sum/difference.
/// Three prediction lines, two delivered-rate lines and at most five sums give
/// (5 * 4 + 5 * 2) * epsilon = 30 * epsilon before outward evaluation. Fewer
/// than 256 outward scalar operations inflate normal terms by less than two;
/// their underflow widening adds less than 256 * `MIN_POSITIVE`. Both fit strictly
/// below 64 * epsilon. This range/operation budget does not use a produced bound.
const COMPLETION_ERROR_UPPER_SECONDS: f64 = 64.0 * f64::EPSILON;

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
fn unequal_epochs_clocks_and_signed_deltas_keep_their_meaning() -> Result<(), FixtureChartError> {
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
/// Detect omitted drift, baseline or actual-Step terms and inflated error bounds.
#[test]
fn known_phase_and_step_predictions_match_independent_dyadic_oracles()
-> Result<(), FixtureChartError> {
    let fixed: AutomaticPrediction = AutomaticPrediction::new(drift_input(0.0))?;
    let fixed_end: AutomaticPhysicalPrediction =
        fixed.complete(completion(7.0 / 16.0, 1.0 / 16.0, None)?)?;
    assert_eq!(fixed_end.point(), -1.0 / 16.0);
    assert!(fixed_end.error() > fixed.physical_error_seconds());
    assert!(fixed_end.error() < COMPLETION_ERROR_UPPER_SECONDS);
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
    assert!(partial.error() > drift.physical_error_seconds());
    assert!(step.error() > drift.physical_error_seconds());
    assert!(full.error() < COMPLETION_ERROR_UPPER_SECONDS);
    assert!(partial.error() < COMPLETION_ERROR_UPPER_SECONDS);
    assert!(step.error() < COMPLETION_ERROR_UPPER_SECONDS);
    let crossed: AutomaticPrediction = AutomaticPrediction::new(drift_input(-1.0 / 8.0))?;
    let crossed_end: AutomaticPhysicalPrediction =
        crossed.complete(completion(1.0 / 4.0, 1.0 / 16.0, None)?)?;
    assert_eq!(crossed_end.point(), -1.0 / 8.0);
    assert!(crossed_end.error() > crossed.physical_error_seconds());
    assert!(crossed_end.error() < COMPLETION_ERROR_UPPER_SECONDS);
    Ok(())
}

/// Equal rates cannot cancel across separately rounded subtraction/addition.
/// # Errors
/// Preserve supported prediction/completion rejection.
/// # Panics
/// Detect fused net-rate accounting, omitted Step subtraction or inflated bounds.
#[test]
fn equal_rates_keep_nonfused_rounding_and_independent_step() -> Result<(), FixtureChartError> {
    let mut raw: AutomaticPredictionInput = drift_input(0.0);
    raw.projected_phase_seconds = f64::from_bits(0x3c70_0000_0000_0000);
    raw.actual_phase_seconds = 0.0;
    raw.actual_rate_seconds_per_second = 0.0;
    let prediction: AutomaticPrediction = AutomaticPrediction::new(raw)?;
    let no_step: AutomaticPhysicalPrediction = prediction.complete(completion(0.5, 0.5, None)?)?;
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
    assert!(step.error() >= f64::from_bits(0x3c70_0000_0000_0000));
    assert!(no_step.error() < COMPLETION_ERROR_UPPER_SECONDS);
    assert!(step.error() < COMPLETION_ERROR_UPPER_SECONDS);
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
fn intermediate_overflow_underflow_and_bound_exhaustion_refuse() -> Result<(), FixtureChartError> {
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
