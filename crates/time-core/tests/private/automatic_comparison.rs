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
// Existing private test module extracted without changing its module identity.
use super::{
    FixtureAutomaticCorrectionProfile, FixtureAutomaticError, FixtureAutomaticSelection, Ordering,
    RawProfile, SourceLine, binary_parts, sum_compare, threshold_selection,
};
use garde::Validate as _;
use std::{fmt, io, num::NonZeroU64};
use time_domain::{
    ActiveAwakeNs, ExchangeArithmetic, MonotonicNs, UtcCoordinateQ32, exchange_arithmetic,
};

use crate::{
    FixtureAdaptiveChartView, FixtureAdaptiveHistory, FixtureAffineChart, FixtureChartBatch,
    FixtureChartCombinationOutcome, FixtureChartCombinedEstimate, FixtureChartDomain,
    FixtureChartFrames, FixtureChartInterval, FixtureChartOutcome, FixtureChartProjection,
    FixtureCombinationParameters, FixtureCombinationState, FixtureContext,
    FixtureControllerClockMap, FixtureControllerClockMapInput, FixtureMinimum, FixtureObservation,
    FixturePhaseBaseline, FixturePhaseNow, FixturePrincipalParameters, FixturePrincipalStratum,
    FixtureProjectedBatch, FixtureProjectedInterval, FixtureProjectionTerms,
    FixtureRateClockContext, FixtureStepDirections, FixtureStepLimits, FixtureStepUpdateWindow,
    enclose_fixture_chart_projection, enclose_fixture_projection,
};

/// All setup failures retain the actual checked constructor's diagnostic.
type PredictionTestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Nanoseconds per fixture second; every declared span remains below 2^53 ns.
const PREDICTION_SECOND: u64 = 1_000_000_000;

/// Literal exact-real triples challenge rounded-addition and exponent shortcuts.
/// # Panics
/// Reject an incorrect order or failure to refuse an unsupported input.
#[test]
fn exact_sum_comparison_keeps_low_bits_and_supported_boundaries() {
    let cases: [(f64, f64, f64, Ordering); 11] = [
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
        (1.0, 1.0, 2.0, Ordering::Equal),
        (1.0, 0.5, 2.0, Ordering::Less),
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

/// The raw decoder refuses a normal negative input before discarding its sign.
/// # Panics
/// Reject a lost refusal or the wrong exact positive significand/exponent pair.
#[test]
fn binary_parts_refuses_negative_normal_with_exact_positive_control() {
    assert_eq!(binary_parts(-1.0), None);
    assert_eq!(
        binary_parts(1.0),
        Some((4_503_599_627_370_496_u64, -52_i32))
    );
}

/// Exercise mandatory raw Garde validation before public threshold diagnostics.
/// # Errors
/// Preserve real Step-limit construction failures.
/// # Panics
/// Reject an accepted negative raw threshold or refusal of its healthy neighbor.
#[test]
fn raw_profile_validator_rejects_negative_threshold_with_checked_step_limits()
-> PredictionTestResult {
    let limits: FixtureStepLimits =
        prediction_setup(FixtureStepLimits::new(1.0, FixtureStepDirections::Both))?;
    let invalid: RawProfile = RawProfile {
        value: FixtureAutomaticCorrectionProfile {
            threshold: -1.0,
            window: FixtureStepUpdateWindow::Disabled,
            limits,
        },
    };
    assert!(invalid.validate().is_err());
    let healthy: RawProfile = RawProfile {
        value: FixtureAutomaticCorrectionProfile {
            threshold: 0.25,
            window: FixtureStepUpdateWindow::Disabled,
            limits,
        },
    };
    assert!(healthy.validate().is_ok());
    assert_eq!(healthy.value.threshold_seconds(), 0.25);
    Ok(())
}

/// Preserve constructor diagnostics instead of turning broken setup into refusal.
/// # Errors
/// Report the original checked fixture failure.
/// # Panics
/// Reject any refusal of the independently declared healthy fixture.
fn prediction_setup<T, E: fmt::Debug>(value: Result<T, E>) -> PredictionTestResult<T> {
    assert!(
        value.is_ok(),
        "healthy prediction setup: {:?}",
        value.as_ref().err()
    );
    value.map_err(|error: E| io::Error::other(format!("prediction setup: {error:?}")).into())
}

/// Admit positive fixture identities without manufacturing a default identity.
/// # Errors
/// Reject zero fixture labels.
fn prediction_label(raw: u64) -> PredictionTestResult<NonZeroU64> {
    NonZeroU64::new(raw).ok_or_else(|| io::Error::other("zero prediction label").into())
}

/// Build a real checked chart with independently specified inclusive boundaries.
/// # Errors
/// Preserve identity, domain and coefficient admission failures.
fn prediction_chart(
    start: u64,
    end: u64,
    source_frame: u64,
    source_generation: u64,
) -> PredictionTestResult<FixtureAffineChart> {
    prediction_setup(FixtureAffineChart::new(
        prediction_setup(FixtureChartFrames::new(
            prediction_label(source_frame)?,
            prediction_label(source_generation)?,
            prediction_label(19)?,
            prediction_label(29)?,
        ))?,
        prediction_setup(FixtureChartDomain::new(
            MonotonicNs::new(start * PREDICTION_SECOND),
            MonotonicNs::new(4 * PREDICTION_SECOND),
            MonotonicNs::new(end * PREDICTION_SECOND),
        ))?,
        0.5,
        1.0 / 64.0,
    ))
}

/// Append one actual exchange-derived observation, retaining all checked layers.
/// # Errors
/// Preserve Q32, exchange, observation and history admission failures.
fn append_prediction_observation(
    history: &mut FixtureAdaptiveHistory,
    context: FixtureContext,
    second: u64,
    phase_q32: i128,
) -> PredictionTestResult {
    let zero: UtcCoordinateQ32 = prediction_setup(UtcCoordinateQ32::new(0))?;
    let phase: UtcCoordinateQ32 = prediction_setup(UtcCoordinateQ32::new(phase_q32))?;
    let exchange: ExchangeArithmetic =
        prediction_setup(exchange_arithmetic(zero, phase, phase, zero))?;
    let observation: FixtureObservation = prediction_setup(FixtureObservation::new(
        context,
        MonotonicNs::new(second * PREDICTION_SECOND),
        exchange.offset(),
        1.0,
    ))?;
    prediction_setup(history.try_append(observation))?;
    Ok(())
}

/// Fit constant 5/8 seconds plus [c,-2c,c], whose OLS mean/slope are 5/8 and zero.
/// # Errors
/// Preserve checked history and actual fit construction failures.
fn prediction_history() -> PredictionTestResult<(FixtureContext, FixtureAdaptiveHistory)> {
    let context: FixtureContext = FixtureContext::new(
        prediction_label(11)?,
        prediction_label(17)?,
        prediction_label(23)?,
    );
    let mut history: FixtureAdaptiveHistory =
        prediction_setup(FixtureAdaptiveHistory::new(context, 3))?;
    append_prediction_observation(&mut history, context, 2, (5_i128 << 29) + (1_i128 << 20))?;
    append_prediction_observation(&mut history, context, 3, (5_i128 << 29) - (1_i128 << 21))?;
    append_prediction_observation(&mut history, context, 4, (5_i128 << 29) + (1_i128 << 20))?;
    Ok((context, history))
}

/// Project checked fitted history through the supplied chart at the interior 5s epoch.
/// # Errors
/// Preserve absent-fit and actual projection/enclosure failures.
fn prediction_entry<'chart>(
    history: &FixtureAdaptiveHistory,
    context: FixtureContext,
    chart: &'chart FixtureAffineChart,
) -> PredictionTestResult<FixtureChartInterval<'chart>> {
    let view: FixtureAdaptiveChartView<'_, '_> =
        prediction_setup(history.prepare_chart(context, FixtureChartOutcome::Known(chart)))?
            .ok_or_else(|| io::Error::other("missing prediction fit"))?;
    let projection: FixtureChartProjection<'_> = prediction_setup(view.project_tracking(
        view.context(),
        2,
        MonotonicNs::new(4 * PREDICTION_SECOND),
        MonotonicNs::new(5 * PREDICTION_SECOND),
        prediction_setup(FixtureProjectionTerms::new(0.25, 0.0, 0.125))?,
        1.0 / 1024.0,
    ))?;
    prediction_setup(enclose_fixture_chart_projection(&projection))
}

/// Obtain `SourceLine` only from the published result of the real combination owner.
/// # Errors
/// Preserve every checked seed/combination failure and an absent ready estimate.
/// # Panics
/// Reject a substituted source identity or a changed independent fit point.
fn retained_prediction_line(start: u64, end: u64) -> PredictionTestResult<SourceLine> {
    let chart: FixtureAffineChart = prediction_chart(start, end, 17, 23)?;
    let (context, history): (FixtureContext, FixtureAdaptiveHistory) = prediction_history()?;
    let entry: FixtureChartInterval<'_> = prediction_entry(&history, context, &chart)?;
    let originals: [FixtureProjectedInterval; 1] = [prediction_setup(enclose_fixture_projection(
        entry.projection().source_projection(),
    ))?];
    let original_batch: FixtureProjectedBatch<'_> = prediction_setup(FixtureProjectedBatch::new(
        prediction_label(17)?,
        prediction_label(23)?,
        MonotonicNs::new(5 * PREDICTION_SECOND),
        &originals,
    ))?;
    let strata: [FixturePrincipalStratum; 1] = [prediction_setup(FixturePrincipalStratum::new(
        prediction_label(11)?,
        2,
    ))?];
    let mut producer: FixtureCombinationState = prediction_setup(FixtureCombinationState::seed(
        &[prediction_label(11)?],
        prediction_setup(FixturePrincipalParameters::new(1.0 / 1024.0, 0.0))?,
        prediction_setup(FixtureCombinationParameters::new(2.0, 0.0))?,
        prediction_setup(FixtureMinimum::new(1))?,
        &original_batch,
        &strata,
    ))?;
    let entries: [FixtureChartInterval<'_>; 1] = [entry];
    let batch: FixtureChartBatch<'_, '_> = prediction_setup(FixtureChartBatch::new(
        &chart,
        MonotonicNs::new(5 * PREDICTION_SECOND),
        &entries,
    ))?;
    let outcome: FixtureChartCombinationOutcome<'_, '_, '_> =
        prediction_setup(producer.advance_chart(&chart, &batch, &strata))?;
    let estimate: &FixtureChartCombinedEstimate<'_, '_, '_> = outcome
        .combined()
        .ok_or_else(|| io::Error::other("missing ready prediction estimate"))?;
    assert_eq!(estimate.source_context(), context);
    // At 5s: 5/8 - (1/2 + (5-4)/64) = 7/64; the chart slope is -1/64.
    assert_eq!(estimate.phase_seconds(), 7.0 / 64.0);
    assert_eq!(estimate.phase_rate_seconds_per_second(), -1.0 / 64.0);
    Ok(SourceLine::from_estimate(estimate))
}

/// Admit a finite independent actual-clock line C(t)=1/8+t/32 on its own chart.
/// # Errors
/// Preserve real baseline/map construction failures.
fn prediction_map(
    chart: &FixtureAffineChart,
    valid_until: u64,
) -> PredictionTestResult<FixtureControllerClockMap> {
    let clocks: FixtureRateClockContext = FixtureRateClockContext::new(
        prediction_label(101)?,
        prediction_label(103)?,
        prediction_label(107)?,
    );
    prediction_setup(FixtureControllerClockMap::new(
        chart,
        prediction_setup(FixturePhaseBaseline::new(1.0 / 16.0))?,
        FixtureControllerClockMapInput {
            reference: FixturePhaseNow::new(clocks, ActiveAwakeNs::new(0), MonotonicNs::new(0)),
            valid_until: MonotonicNs::new(valid_until * PREDICTION_SECOND),
            active_ratio: 0.5,
            active_ratio_error: 0.0,
            actual_phase: 1.0 / 8.0,
            actual_phase_error: 0.0,
            actual_rate: 1.0 / 32.0,
            actual_rate_error: 0.0,
        },
    ))
}

/// A checked map from a different source coordinate remains foreign to this line.
/// # Errors
/// Preserve actual source and independently valid map setup failures.
/// # Panics
/// Reject lost frame/generation refusal or refusal of the matching healthy map.
#[test]
fn retained_source_prediction_checks_each_independent_map_identity() -> PredictionTestResult {
    let line: SourceLine = retained_prediction_line(0, 64)?;
    let matching: FixtureAffineChart = prediction_chart(0, 64, 17, 23)?;
    let foreign_frame: FixtureAffineChart = prediction_chart(0, 64, 31, 23)?;
    let foreign_generation: FixtureAffineChart = prediction_chart(0, 64, 17, 37)?;
    let at: MonotonicNs = MonotonicNs::new(9 * PREDICTION_SECOND);
    assert!(line.predict(prediction_map(&matching, 64)?, at).is_ok());
    assert!(matches!(
        line.predict(prediction_map(&foreign_frame, 64)?, at),
        Err(FixtureAutomaticError::CurrentPhysicalUnavailable)
    ));
    assert!(matches!(
        line.predict(prediction_map(&foreign_generation, 64)?, at),
        Err(FixtureAutomaticError::CurrentPhysicalUnavailable)
    ));
    Ok(())
}

/// Independent checked domains must each bound the actual helper query.
/// # Errors
/// Preserve real retained-source and map-domain construction failures.
/// # Panics
/// Reject an expired source/map admission or refusal of its interior neighbor.
#[test]
fn retained_source_prediction_checks_source_and_map_domains_separately() -> PredictionTestResult {
    let narrow: SourceLine = retained_prediction_line(2, 10)?;
    let broad: SourceLine = retained_prediction_line(0, 64)?;
    let map_chart: FixtureAffineChart = prediction_chart(0, 64, 17, 23)?;
    let broad_map: FixtureControllerClockMap = prediction_map(&map_chart, 64)?;
    let short_map: FixtureControllerClockMap = prediction_map(&map_chart, 10)?;
    assert!(
        narrow
            .predict(broad_map, MonotonicNs::new(9 * PREDICTION_SECOND))
            .is_ok()
    );
    assert!(matches!(
        narrow.predict(broad_map, MonotonicNs::new(11 * PREDICTION_SECOND)),
        Err(FixtureAutomaticError::CurrentPhysicalUnavailable)
    ));
    assert!(
        broad
            .predict(short_map, MonotonicNs::new(9 * PREDICTION_SECOND))
            .is_ok()
    );
    assert!(matches!(
        broad.predict(short_map, MonotonicNs::new(11 * PREDICTION_SECOND)),
        Err(FixtureAutomaticError::CurrentPhysicalUnavailable)
    ));
    Ok(())
}

/// Source and map windows include their exact endpoints and adjacent interior ns.
/// # Errors
/// Preserve genuine estimate/map setup and supported prediction failures.
/// # Panics
/// Reject endpoint refusal or a point differing from independent dyadic truth.
#[test]
fn retained_source_prediction_includes_endpoints_and_one_ns_neighbors() -> PredictionTestResult {
    let line: SourceLine = retained_prediction_line(0, 64)?;
    let chart: FixtureAffineChart = prediction_chart(0, 64, 17, 23)?;
    let map: FixtureControllerClockMap = prediction_map(&chart, 64)?;
    let start: super::AutomaticPrediction =
        prediction_setup(line.predict(map, MonotonicNs::new(0)))?;
    let end: super::AutomaticPrediction =
        prediction_setup(line.predict(map, MonotonicNs::new(64 * PREDICTION_SECOND)))?;
    // Independent physical line: 5/8 - (1/8+t/32) = 1/2-t/32.
    assert_eq!(start.source_seconds(), 5.0 / 8.0);
    assert_eq!(start.actual_seconds(), 1.0 / 8.0);
    assert_eq!(start.physical_seconds(), 0.5);
    assert_eq!(end.source_seconds(), 5.0 / 8.0);
    assert_eq!(end.actual_seconds(), 17.0 / 8.0);
    assert_eq!(end.physical_seconds(), -1.5);
    assert!(line.predict(map, MonotonicNs::new(1)).is_ok());
    assert!(
        line.predict(map, MonotonicNs::new(64 * PREDICTION_SECOND - 1))
            .is_ok()
    );
    Ok(())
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

/// Each typed diagnostic source must remain the error's original embedded object.
/// # Errors
/// Report a differently typed required diagnostic cause.
/// # Panics
/// Reject missing or substituted source objects, changed causes or leaf sources.
fn assert_original_automatic_error_source(
    error: &FixtureAutomaticError,
) -> Result<(), &'static str> {
    use std::error::Error as _;

    use crate::{
        FixtureBaselineError, FixtureChartError, FixturePhaseError, FixturePhaseNumericError,
        FixturePhaseNumericField, FixturePhaseNumericIssue, FixtureStepError,
    };

    let linked: Option<&(dyn std::error::Error + 'static)> = error.source();
    assert_eq!(
        linked.is_some(),
        matches!(
            error,
            FixtureAutomaticError::Configuration { .. }
                | FixtureAutomaticError::Phase { .. }
                | FixtureAutomaticError::Step { .. }
                | FixtureAutomaticError::ClockMap { .. }
                | FixtureAutomaticError::Prediction { .. }
                | FixtureAutomaticError::IntentNumeric { .. }
        ),
        "typed automatic diagnostics retain their original cause; leaves have none"
    );
    match error {
        FixtureAutomaticError::Configuration { source } => {
            let actual: &FixturePhaseNumericError = linked
                .and_then(|cause| cause.downcast_ref::<FixturePhaseNumericError>())
                .ok_or("configuration retains its original numerical cause")?;
            assert!(std::ptr::eq(actual, source));
            assert_eq!(
                *actual,
                FixturePhaseNumericError::Input {
                    field: FixturePhaseNumericField::AutomaticThreshold,
                    issue: FixturePhaseNumericIssue::NonFinite,
                }
            );
        }
        FixtureAutomaticError::Phase { source } => {
            let actual: &FixturePhaseError = linked
                .and_then(|cause| cause.downcast_ref::<FixturePhaseError>())
                .ok_or("phase refusal retains its original owner cause")?;
            assert!(std::ptr::eq(actual, source));
            assert!(matches!(actual, FixturePhaseError::ClockContextMismatch));
        }
        FixtureAutomaticError::Step { source } => {
            let actual: &FixtureStepError = linked
                .and_then(|cause| cause.downcast_ref::<FixtureStepError>())
                .ok_or("step refusal retains its original step cause")?;
            assert!(std::ptr::eq(actual, source));
            assert!(matches!(actual, FixtureStepError::Receipt));
        }
        FixtureAutomaticError::ClockMap { source } => {
            let actual: &FixtureBaselineError = linked
                .and_then(|cause| cause.downcast_ref::<FixtureBaselineError>())
                .ok_or("map refusal retains its original map cause")?;
            assert!(std::ptr::eq(actual, source));
            assert!(matches!(actual, FixtureBaselineError::Map));
        }
        FixtureAutomaticError::Prediction { source } => {
            let actual: &FixtureChartError = linked
                .and_then(|cause| cause.downcast_ref::<FixtureChartError>())
                .ok_or("prediction retains its original arithmetic cause")?;
            assert!(std::ptr::eq(actual, source));
            assert!(matches!(
                actual,
                FixtureChartError::HistoryOutsideDomain { index: 734_291 }
            ));
        }
        FixtureAutomaticError::IntentNumeric { source } => {
            let actual: &FixturePhaseNumericError = linked
                .and_then(|cause| cause.downcast_ref::<FixturePhaseNumericError>())
                .ok_or("intent retains its distinct original numerical cause")?;
            assert!(std::ptr::eq(actual, source));
            assert_eq!(*actual, FixturePhaseNumericError::AggregateLimit);
        }
        FixtureAutomaticError::Disabled
        | FixtureAutomaticError::NoDecision
        | FixtureAutomaticError::NoUsefulIntent
        | FixtureAutomaticError::AmbiguousThreshold
        | FixtureAutomaticError::CurrentPhysicalUnavailable
        | FixtureAutomaticError::CurrentPhysicalOpposesIntent
        | FixtureAutomaticError::CurrentPhysicalBelowIntent
        | FixtureAutomaticError::StepThresholdNoLongerSupported => assert!(linked.is_none()),
    }
    Ok(())
}

/// Public diagnostics keep fixed text while preserving the original typed cause.
/// # Errors
/// Report a differently typed required diagnostic cause.
/// # Panics
/// Reject leaked payloads, merged error roles, lost causes or substituted links.
#[test]
fn automatic_error_diagnostics_keep_closed_text_and_original_typed_sources()
-> Result<(), &'static str> {
    use crate::{
        FixtureBaselineError, FixtureChartError, FixturePhaseError, FixturePhaseNumericError,
        FixturePhaseNumericField, FixturePhaseNumericIssue, FixtureStepError,
    };

    let cases: [(FixtureAutomaticError, &str); 14] = [
        (
            FixtureAutomaticError::Configuration {
                source: FixturePhaseNumericError::Input {
                    field: FixturePhaseNumericField::AutomaticThreshold,
                    issue: FixturePhaseNumericIssue::NonFinite,
                },
            },
            "automatic correction: configuration",
        ),
        (
            FixtureAutomaticError::Phase {
                source: FixturePhaseError::ClockContextMismatch,
            },
            "automatic correction: phase guard",
        ),
        (
            FixtureAutomaticError::Step {
                source: FixtureStepError::Receipt,
            },
            "automatic correction: step guard",
        ),
        (
            FixtureAutomaticError::ClockMap {
                source: FixtureBaselineError::Map,
            },
            "automatic correction: clock map",
        ),
        (
            FixtureAutomaticError::Prediction {
                source: FixtureChartError::HistoryOutsideDomain { index: 734_291 },
            },
            "automatic correction: prediction arithmetic",
        ),
        (
            FixtureAutomaticError::IntentNumeric {
                source: FixturePhaseNumericError::AggregateLimit,
            },
            "automatic correction: intent arithmetic",
        ),
        (
            FixtureAutomaticError::Disabled,
            "automatic correction: disabled",
        ),
        (
            FixtureAutomaticError::NoDecision,
            "automatic correction: no decision",
        ),
        (
            FixtureAutomaticError::NoUsefulIntent,
            "automatic correction: no useful intent",
        ),
        (
            FixtureAutomaticError::AmbiguousThreshold,
            "automatic correction: ambiguous threshold",
        ),
        (
            FixtureAutomaticError::CurrentPhysicalUnavailable,
            "automatic correction: prediction unavailable",
        ),
        (
            FixtureAutomaticError::CurrentPhysicalOpposesIntent,
            "automatic correction: prediction opposes intent",
        ),
        (
            FixtureAutomaticError::CurrentPhysicalBelowIntent,
            "automatic correction: prediction below intent",
        ),
        (
            FixtureAutomaticError::StepThresholdNoLongerSupported,
            "automatic correction: step threshold no longer supported",
        ),
    ];
    for (error, expected) in cases {
        let display: String = error.to_string();
        let debug: String = format!("{error:?}");
        assert_eq!(display, expected);
        assert_eq!(debug, expected);
        assert!(!display.contains("734291"));
        assert_original_automatic_error_source(&error)?;
    }
    Ok(())
}
