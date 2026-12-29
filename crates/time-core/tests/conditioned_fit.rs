// SPDX-License-Identifier: GPL-2.0-only
//! Independent N2a suffix, affine-fit and enclosure acceptance facts.
//!
//! The oscillator and quality cases use the independent derivations below.
//! The residual-scale cases use the C19 independent integer-rounding oracle
//! and the exact identities recorded alongside each new fixture.
//! C21 compares squared rationals for adjacent root bounds and separately
//! rounds every point operation. It uses no product floating-point helper.
//! C25 uses pairwise rational slopes and an independent integer ties-to-even
//! model for the normalized point signs and counts on each original chart.
//! C26 checks the first passing suffix or explicit floor, then uses the
//! exact projections and separately rounded statistics of that suffix.
//! C27 checks the S145 retained observation and the exact decision cutoff
//! when a shrinking fit leaves only part of the earlier history in range.
//! C40 projects exact weighted lines using rational normal equations and
//! separately rounded operations. Its targets are recorded in the C40 task.
//! C41 applies the fitted-mean functional to the inverse normal matrix.
//! Independent rational squares determine the adjacent root bounds.
//! The remaining rational targets and prescribed rounded point bits were frozen before
//! candidate observation in `n2-oracles-v1/{exact_oracles,recipe_controls}.py`.
//! No oracle imports production code. Pairwise and three-row determinant
//! identities establish mathematical truth independently of the five fit passes.
//!
//! Each target's adjacent binary64 floor/ceiling is proved by integer arithmetic.
//! Since returned endpoints are binary64, `lower <= floor(target)` and
//! `upper >= ceiling(target)` are exactly equivalent to rational containment.
//! Given separately asserted point bits, an error at least the upward-rounded
//! exact point-to-target distance proves the promised absolute-error bound.
//! No fitted tolerance, dependency, physical-accuracy or native claim is involved.
#![forbid(unsafe_code)]

use std::{error::Error, num::NonZeroU64, ptr};

/// Guarded delivery of an actual ordered selection to the reference owner.
#[path = "conditioned_fit/reference.rs"]
mod reference;

use time_core::{
    BatchError, ConditionedBatchOutcome, ConditionedFit, ConditionedFitError, ConditionedFitIssue,
    ConditionedFitOperation, ConditionedFitStage, ConditionedNormalizedEstimate,
    ConditionedPhaseSeconds, ConditionedPhaseStandardError, ConditionedProjection,
    ConditionedProjectionError, ConditionedRateRatio, ConditionedRateStandardError,
    ConditionedResidualRuns, ConditionedResidualScale, ConditionedSelection,
    ConditionedSelectionError, ConditionedSelectionStop, ConditionedStandardErrors,
    ConditionedSuffix, ConditionedSuffixOutcome, ConditionedWeightedSecondsSquared,
    ConditionedWindowError, ConfiguredQuorum, DeclaredObservationContext, ExactObservationRow,
    FixtureCombinationDenominatorField, FixtureCombinationError, FixtureCombinationLifecycleStep,
    FixtureCombinationParameters, FixtureCombinationSourceStatus as Contribution,
    FixtureConditionedAgreement, FixtureConditionedCombination,
    FixtureConditionedCombinationError as CombineError,
    FixtureConditionedCombinationParameters as CombineSettings, FixtureConditionedError,
    FixtureConditionedForecast, FixtureConditionedFrequency, FixtureConditionedRefresh,
    FixtureConditionedSource, FixtureConditionedView, FixtureEnclosureError,
    FixtureForecastDifference, FixtureFrequencyAdmission, FixtureFrequencyError,
    FixtureFrequencyProfile, FixtureOperatorFaultBudget, FixtureOperatorSupport,
    FixtureOutcomeKind, FixturePositionRole, FixturePrincipalError, FixturePrincipalParameters,
    FixturePrincipalStep, FixturePrincipalStratum, FixtureProjectionTerms, FixtureReferenceUpdate,
    FixtureRootDistanceLimit, FixtureSeriesDeclaration, FixtureWitness, PreparedConditionedBatch,
    PreparedConditionedPoint, QuorumError, compare_conditioned, fit_conditioned_suffix,
    prepare_conditioned_batch, prepare_conditioned_history, prepare_conditioned_suffix,
};
use time_domain::{
    ExchangeArithmetic, MonotonicDurationNs, MonotonicNs, RationalSign, UtcCoordinateQ32,
    exchange_arithmetic,
};

/// Propagate real product failures separately from assertion/fixture failures.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Exact original corrected-phase denominator; no floating absolute conversion.
const DENOMINATOR: i128 = 8_589_934_592_000_000_000;
/// Exact original numerator for one millisecond.
const MILLISECOND: i128 = DENOMINATOR / 1000;
/// Greatest finite quality divisor reachable through the retained rounded square.
const LARGE_DIVISOR_BITS: u64 = 0x7fef_ffff_ffff_fffe;
/// Original distance producing that square with minimum and precision one.
const LARGE_DISTANCE: f64 = f64::from_bits(0x5fef_ffff_ffff_ffff);
/// Exact original newest seconds forcing full-population time exponent 35.
const GEOMETRY_NEWEST_SECONDS: u64 = (1_u64 << 34) + (1_u64 << 13);

/// Frozen scalar truth with exact comparisons, including square roots of rationals.
#[derive(Clone, Copy)]
struct ScalarFact {
    /// Independently rounded five-pass/lifting result bits.
    point: u64,
    /// Greatest binary64 value no larger than the exact target.
    target_floor: u64,
    /// Least binary64 value no smaller than the exact target.
    target_ceiling: u64,
    /// Least binary64 error enclosing the exact point-to-target distance.
    error_ceiling: u64,
}

/// Retain independently derived literal facts without product arithmetic.
const fn fact(
    point: u64,
    target_floor: u64,
    target_ceiling: u64,
    error_ceiling: u64,
) -> ScalarFact {
    ScalarFact {
        point,
        target_floor,
        target_ceiling,
        error_ceiling,
    }
}

/// Supply legal declarations without asserting actual source or clock authority.
const fn context() -> DeclaredObservationContext {
    DeclaredObservationContext::new(
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
    )
}

/// Construct actual checked rows from independently selected raw references.
/// # Errors
/// Propagates row rejection or an invalid fixture index/key conversion.
/// # Panics
/// Requires equal input lengths for this bounded fixture factory.
fn rows(
    references: &[(u64, bool)],
    phases: &[i128],
    distances: &[f64],
) -> TestResult<Vec<ExactObservationRow>> {
    assert_eq!(references.len(), phases.len());
    assert_eq!(references.len(), distances.len());
    references
        .iter()
        .zip(phases)
        .zip(distances)
        .enumerate()
        .map(|(index, ((reference, phase), distance))| {
            let key = NonZeroU64::new(u64::try_from(index)? + 1).ok_or("fixture key")?;
            Ok(ExactObservationRow::new(
                context(),
                key,
                reference.0,
                reference.1,
                *phase,
                *distance,
            )?)
        })
        .collect()
}

/// Construct whole-second reference fixtures through the checked raw row boundary.
/// # Errors
/// Rejects a seconds-to-nanoseconds fixture overflow or propagates row admission.
fn seconds_rows(
    seconds: &[u64],
    phases: &[i128],
    distances: &[f64],
) -> TestResult<Vec<ExactObservationRow>> {
    let references: Vec<_> = seconds
        .iter()
        .map(|value| {
            value
                .checked_mul(1_000_000_000)
                .map(|whole| (whole, false))
                .ok_or("fixture reference overflow")
        })
        .collect::<Result<_, _>>()?;
    rows(&references, phases, distances)
}

/// Select only the closed ready N1 variant, without constructing replacement data.
/// # Errors
/// Propagates preparation failure or rejects unexpectedly insufficient fixtures.
fn prepared(
    rows: &[ExactObservationRow],
    precision: f64,
) -> TestResult<PreparedConditionedBatch<'_>> {
    match prepare_conditioned_batch(context(), rows, precision)? {
        ConditionedBatchOutcome::Prepared(batch) => Ok(batch),
        ConditionedBatchOutcome::Insufficient(_) => Err("expected prepared batch".into()),
    }
}

/// Borrow an actual ready suffix through its only public producer.
/// # Errors
/// Propagates range failure or rejects an unexpectedly short selected suffix.
fn ready<'batch, 'rows>(
    parent: &'batch PreparedConditionedBatch<'rows>,
    start: usize,
) -> TestResult<ConditionedSuffix<'batch, 'rows>> {
    match prepare_conditioned_suffix(parent, start)? {
        ConditionedSuffixOutcome::Ready(suffix) => Ok(suffix),
        ConditionedSuffixOutcome::Insufficient(_) => Err("expected ready suffix".into()),
    }
}

/// Read one normalized scalar through the distinct public normalized type.
fn normalized(value: ConditionedNormalizedEstimate) -> [f64; 4] {
    [
        value.value(),
        value.lower(),
        value.upper(),
        value.absolute_error(),
    ]
}

/// Read the relative phase correction through its seconds-specific type.
fn phase(value: ConditionedPhaseSeconds) -> [f64; 4] {
    [
        value.value(),
        value.lower(),
        value.upper(),
        value.absolute_error(),
    ]
}

/// Read the frequency ratio through its distinct dimensionless type.
fn rate(value: ConditionedRateRatio) -> [f64; 4] {
    [
        value.value(),
        value.lower(),
        value.upper(),
        value.absolute_error(),
    ]
}

/// Read weighted residual units through their distinct seconds-squared type.
fn sse(value: ConditionedWeightedSecondsSquared) -> [f64; 4] {
    [
        value.value(),
        value.lower(),
        value.upper(),
        value.absolute_error(),
    ]
}

/// Observe every published scalar in fixed normalized-then-lifted order.
fn fields(fit: &ConditionedFit<'_, '_, '_>) -> [[f64; 4]; 6] {
    [
        normalized(fit.normalized_intercept()),
        normalized(fit.normalized_rate()),
        normalized(fit.normalized_weighted_sse()),
        phase(fit.phase_correction_seconds()),
        rate(fit.frequency_ratio()),
        sse(fit.weighted_seconds_squared()),
    ]
}

/// Compare actual bits and exact rational containment without epsilon arithmetic.
/// # Panics
/// Requires all four finite fields, point containment and independently proved bounds.
fn assert_scalar(actual: [f64; 4], expected: ScalarFact) {
    let [point, lower, upper, error] = actual;
    assert!(actual.iter().all(|value| value.is_finite()));
    assert!(error >= 0.0);
    assert!(lower <= point && point <= upper);
    assert_eq!(point.to_bits(), expected.point);
    assert!(lower <= f64::from_bits(expected.target_floor));
    assert!(upper >= f64::from_bits(expected.target_ceiling));
    assert!(error >= f64::from_bits(expected.error_ceiling));
}

/// Check the complete published fit against six independent unit-specific facts.
/// # Panics
/// Requires every scalar contract, actual suffix borrow and exact original anchor.
fn assert_fit(fit: &ConditionedFit<'_, '_, '_>, expected: [ScalarFact; 6]) {
    for (actual, truth) in fields(fit).into_iter().zip(expected) {
        assert_scalar(actual, truth);
    }
    assert!(ptr::eq(
        fit.newest_row(),
        fit.suffix().parent().newest_row()
    ));
    assert_eq!(
        fit.exact_phase_anchor_numerator(),
        fit.newest_row().corrected_phase_numerator()
    );
    assert_eq!(
        fit.exact_phase_anchor_denominator(),
        8_589_934_592_000_000_000
    );
}

/// Reflect a nonzero exact coefficient and its adjacent bounds through zero.
/// The frozen separate-operation recipe is odd under response sign reversal;
/// the SSE and positive absolute error stay unchanged.
const fn reflected(expected: ScalarFact) -> ScalarFact {
    const SIGN: u64 = 1_u64 << 63;
    fact(
        expected.point ^ SIGN,
        expected.target_ceiling ^ SIGN,
        expected.target_floor ^ SIGN,
        expected.error_ceiling,
    )
}

/// Record all publicly observable original row bits and declared context.
type RowSnapshot = (DeclaredObservationContext, NonZeroU64, u64, bool, i128, u64);

/// Snapshot caller data so success and late rejection must preserve its bits.
fn snapshot(rows: &[ExactObservationRow]) -> Vec<RowSnapshot> {
    rows.iter()
        .map(|row| {
            (
                row.context(),
                row.observation_key(),
                row.reference_whole_ns(),
                row.reference_half(),
                row.corrected_phase_numerator(),
                row.peer_distance_seconds().to_bits(),
            )
        })
        .collect()
}

/// Replay the Engine oscillator fixture with a peer on ideal time and zero path delay.
/// Whole elapsed seconds at both rates fit Q32 exactly. The selected multiples of eight
/// also fit the local 100 ns grid, so both wall conversion remainders are zero.
/// # Errors
/// Propagates coordinate, exchange or corrected-phase scale refusal.
fn oscillator_phase(send: u32, read: u32) -> TestResult<i128> {
    const EPOCH: i128 = 3_900_000_000_i128 << 32;
    // Even the greatest u32 elapsed time leaves each sum below 2^66 ticks.
    let t2: i128 = EPOCH + (i128::from(send) << 32);
    let t3: i128 = EPOCH + (i128::from(read) << 32);
    let exchange: ExchangeArithmetic = exchange_arithmetic(
        UtcCoordinateQ32::new(t2 + (i128::from(send) << 22))?,
        UtcCoordinateQ32::new(t2)?,
        UtcCoordinateQ32::new(t3)?,
        UtcCoordinateQ32::new(t3 + (i128::from(read) << 22))?,
    )?;
    Ok(exchange
        .offset()
        .numerator()
        .checked_mul(1_000_000_000)
        .ok_or("phase scale")?)
}

/// Fit the same three phases on explicit labels, retaining the exact newest anchor.
/// Both series are exactly linear. Rounding may give nonzero point residuals.
/// # Errors
/// Propagates row, prefix, suffix or fit errors and unexpected batch readiness.
/// # Panics
/// Requires checked membership, original row custody and zero in both enclosures.
fn oscillator_rate(labels: [u64; 3], phases: &[i128; 3]) -> TestResult<ConditionedRateRatio> {
    const PRECISION: f64 = 1.0 / 1_048_576.0;
    let input: Vec<ExactObservationRow> = seconds_rows(&labels, phases, &[1.0 / 32.0; 3])?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    for count in 0_usize..3 {
        let prefix: &[ExactObservationRow] = &input[..count];
        let ConditionedBatchOutcome::Insufficient(short): ConditionedBatchOutcome<'_> =
            prepare_conditioned_batch(context(), prefix, PRECISION)?
        else {
            return Err("premature oscillator fit".into());
        };
        assert_eq!(short.sample_count(), count);
        assert!(ptr::eq(short.original_rows(), prefix));
    }
    let newer: DeclaredObservationContext = DeclaredObservationContext::new(
        context().logical_source(),
        context().configuration_generation(),
        context().association_generation(),
        context().clock_generation(),
        NonZeroU64::new(2).ok_or("mapping generation")?,
        context().path_generation(),
    );
    assert!(matches!(
        prepare_conditioned_batch(newer, &input, PRECISION),
        Err(ConditionedWindowError::ContextMismatch { index: 0 })
    ));
    let newest: &ExactObservationRow = input.last().ok_or("missing anchor")?;
    let repeated: ExactObservationRow = ExactObservationRow::new(
        newest.context(),
        input[0].observation_key(),
        newest.reference_whole_ns(),
        newest.reference_half(),
        newest.corrected_phase_numerator(),
        newest.peer_distance_seconds(),
    )?;
    assert!(matches!(
        prepare_conditioned_batch(context(), &[input[0], input[1], repeated], PRECISION),
        Err(ConditionedWindowError::DuplicateObservationKey { index: 2 })
    ));

    let batch: PreparedConditionedBatch<'_> = prepared(&input, PRECISION)?;
    let suffix: ConditionedSuffix<'_, '_> = ready(&batch, 0)?;
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
    assert!(ptr::eq(fit.newest_row(), newest));
    assert_eq!(fit.exact_phase_anchor_numerator(), -369_098_752_000_000_000);
    assert_eq!(
        fit.exact_phase_anchor_denominator(),
        8_589_934_592_000_000_000
    );
    let correction: ConditionedPhaseSeconds = fit.phase_correction_seconds();
    let residual: ConditionedWeightedSecondsSquared = fit.weighted_seconds_squared();
    assert!(correction.lower() <= 0.0 && correction.upper() >= 0.0);
    assert!(residual.lower() <= 0.0 && residual.upper() >= 0.0);
    assert_eq!(snapshot(&input), before);
    Ok(fit.frequency_ratio())
}

/// A local clock gaining 1/1024 gives phase −midpoint/1024. Each phase change
/// spans 20 s of midpoint time but 24 s of receipt time. Even an exact residual
/// check alone cannot distinguish the resulting slopes −1/1024 and −5/6144.
/// # Errors
/// Propagates rejection anywhere from the exact exchange through the fit.
/// # Panics
/// Requires both disjoint rate intervals to enclose their own rational targets.
#[test]
fn midpoint_rate_excludes_receipt_time_bias() -> TestResult {
    let phases: [i128; 3] = [
        oscillator_phase(0, 8)?,
        oscillator_phase(16, 32)?,
        oscillator_phase(32, 56)?,
    ];
    assert_eq!(
        phases,
        [
            -33_554_432_000_000_000,
            -201_326_592_000_000_000,
            -369_098_752_000_000_000
        ]
    );
    let midpoint: ConditionedRateRatio = oscillator_rate([4, 24, 44], &phases)?;
    let receipt: ConditionedRateRatio = oscillator_rate([8, 32, 56], &phases)?;
    assert!(midpoint.lower() <= -1.0 / 1024.0 && midpoint.upper() >= -1.0 / 1024.0);
    // 5 * 2^63 / 6144 has integer part 0x1aaaaaaaaaaaaa and remainder 4096.
    // Negation reverses the adjacent binary64 bounds.
    assert!(receipt.lower() <= f64::from_bits(0xbf4a_aaaa_aaaa_aaab));
    assert!(receipt.upper() >= f64::from_bits(0xbf4a_aaaa_aaaa_aaaa));
    assert!(midpoint.upper() < receipt.lower());
    Ok(())
}

/// Fit the three checked quality rows at the supplied precision in seconds.
/// Borrow the original rows through the fit without changing history.
/// # Errors
/// Propagates batch, suffix or fit refusal and missing points.
/// # Panics
/// Requires the exact newest anchor and each original row's expected divisor.
fn weighted_rate(
    input: &[ExactObservationRow],
    precision: f64,
    divisors: [f64; 3],
) -> TestResult<ConditionedRateRatio> {
    let batch: PreparedConditionedBatch<'_> = prepared(input, precision)?;
    assert_eq!(
        batch.current_precision_seconds().to_bits(),
        precision.to_bits()
    );
    let suffix: ConditionedSuffix<'_, '_> = ready(&batch, 0)?;
    assert_eq!(suffix.sample_count(), divisors.len());
    for (index, expected) in divisors.into_iter().enumerate() {
        let point: &PreparedConditionedPoint<'_> =
            suffix.point(index).ok_or("missing quality point")?;
        assert!(ptr::eq(point.original_row(), &raw const input[index]));
        assert_eq!(point.variance_divisor().to_bits(), expected.to_bits());
    }
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
    assert!(ptr::eq(fit.newest_row(), &raw const input[2]));
    assert_eq!(fit.newest_row().reference_whole_ns(), 2_031_250_000);
    assert_eq!(
        fit.exact_phase_anchor_numerator(),
        2_097_152_000_000_000_000
    );
    assert_eq!(
        fit.exact_phase_anchor_denominator(),
        8_589_934_592_000_000_000
    );
    Ok(fit.frequency_ratio())
}

/// At one-second spacing the phases are `[254, 254, 250] / 1024` seconds.
/// With weights `[1, 1, 1/d]`, weighted pairwise products of phase and time
/// differences sum to −12/(1024 d) and squared time differences to (d + 5)/d.
/// # Errors
/// Propagates checked row and fit errors or an unexpected two-row fit.
/// # Panics
/// Requires disjoint rate enclosures, original order and an unchanged input.
#[test]
fn conditional_peer_distance_uses_current_precision() -> TestResult {
    // Each conditional Engine row gives midpoint ns, exact phase numerator
    // and binary64 bits of the peer distance in seconds.
    let peer_rows: [(u64, i128, u64); 3] = [
        (31_250_000, 2_130_706_432_000_000_000, 0x3f74_0000_0000_0000),
        (
            1_031_250_000,
            2_130_706_432_000_000_000,
            0x3f74_0000_0000_0000,
        ),
        (
            2_031_250_000,
            2_097_152_000_000_000_000,
            0x3f82_0000_0000_0000,
        ),
    ];
    let references: [(u64, bool); 3] = peer_rows.map(|(ns, _, _)| (ns, false));
    let phases: [i128; 3] = peer_rows.map(|(_, numerator, _)| numerator);
    let distances: [f64; 3] = peer_rows.map(|(_, _, bits)| f64::from_bits(bits));
    let peers: Vec<ExactObservationRow> = rows(&references, &phases, &distances)?;
    let before: Vec<RowSnapshot> = snapshot(&peers);
    let precision: f64 = 1.0 / 2048.0;
    let prefix: &[ExactObservationRow] = &peers[..2];
    let ConditionedBatchOutcome::Insufficient(short): ConditionedBatchOutcome<'_> =
        prepare_conditioned_batch(context(), prefix, precision)?
    else {
        return Err("premature quality fit".into());
    };
    assert_eq!(short.sample_count(), 2);
    assert!(ptr::eq(short.original_rows(), prefix));
    assert!(matches!(
        prepare_conditioned_batch(context(), &[peers[0], peers[2], peers[1]], precision),
        Err(ConditionedWindowError::NonIncreasingReference { index: 2 })
    ));

    // Median equals minimum. Squaring the excess over minimum in precision
    // units gives 8², 4² or 16² when changing only precision or last distance.
    let current: ConditionedRateRatio = weighted_rate(&peers, precision, [1.0, 1.0, 64.0])?;
    let historical: ConditionedRateRatio = weighted_rate(&peers, 1.0 / 1024.0, [1.0, 1.0, 16.0])?;
    let [first, second, last]: [f64; 3] = distances;
    let roots: Vec<ExactObservationRow> =
        rows(&references, &phases, &[first, second, 13.0 / 1024.0])?;
    let root: ConditionedRateRatio = weighted_rate(&roots, precision, [1.0, 1.0, 256.0])?;
    for (estimate, divisor) in [(historical, 16.0_f64), (current, 64.0), (root, 256.0)] {
        // Scaling the exact magnitudes by 2^63, 2^65 and 2^67 leaves
        // fractions 2/7, 4/23 and 8/87 of a unit. Each rounds toward zero.
        let ceiling: f64 = -12.0 / (1024.0 * (divisor + 5.0));
        assert!(estimate.lower() <= ceiling.next_down());
        assert!(estimate.upper() >= ceiling);
    }
    // Carry this Engine example through the history owner. Use the other
    // precision during warmup to make stale precision observable on publication.
    for (warmup, active, expected) in [
        (1.0 / 1024.0, precision, current),
        (precision, 1.0 / 1024.0, historical),
    ] {
        let mut history: time_core::ConditionedHistory =
            time_core::ConditionedHistory::new(context(), 3)?;
        for row in prefix {
            history.prepare_append(*row, warmup)?.commit();
        }
        let prepared: time_core::PreparedConditionedAppend<'_> =
            history.prepare_append(peers[2], active)?;
        assert_eq!(snapshot(prepared.input_rows()), before);
        prepared.commit();
        let committed: &time_core::ConditionedHistoryReport =
            history.report().ok_or("missing Engine example report")?;
        assert_eq!(
            rate(committed.frequency_ratio()).map(f64::to_bits),
            rate(expected).map(f64::to_bits)
        );
        assert_eq!(snapshot(history.original_rows()), before);
    }
    assert!(historical.upper() < current.lower());
    assert!(current.upper() < root.lower());

    // Moving only the larger distance to the middle restores symmetric
    // endpoint weights. The slope is then half the endpoint phase change.
    let unsorted: Vec<ExactObservationRow> = rows(&references, &phases, &[first, last, second])?;
    let middle: ConditionedRateRatio = weighted_rate(&unsorted, precision, [1.0, 64.0, 1.0])?;
    assert!(middle.lower() <= -2.0 / 1024.0 && middle.upper() >= -2.0 / 1024.0);
    assert!(middle.upper() < historical.lower());
    assert_eq!(snapshot(&peers), before);
    check_extended_population()
}

/// Keep the original fit borrowed while extending its population by half a
/// nanosecond. The median moves from 1 to 2, so the spread moves from 1/4
/// to 1. Both distant rows now have divisor (1 + 7/4)², including row three.
/// # Errors
/// Preserve any failure to construct, prepare or fit the exact observations.
/// # Panics
/// Require unchanged original facts and distinct rational rate enclosures.
fn check_extended_population() -> TestResult {
    let high: i128 = i128::MAX;
    let low: i128 = high - (1 << 22);
    let input: Vec<ExactObservationRow> = rows(
        &[(10, false), (10, true), (11, false), (11, true)],
        &[high, high, low, low],
        &[1.0, 1.0, 3.0, 3.0],
    )?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let prior: PreparedConditionedBatch<'_> = prepared(&input[..3], 0.25)?;
    let original: ConditionedSuffix<'_, '_> = ready(&prior, 0)?;
    let first: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&original)?;
    let changed: DeclaredObservationContext = DeclaredObservationContext::new(
        context().logical_source(),
        context().configuration_generation(),
        context().association_generation(),
        context().clock_generation(),
        NonZeroU64::new(2).ok_or("mapping generation")?,
        context().path_generation(),
    );
    assert!(matches!(
        prepare_conditioned_batch(changed, &input, 0.25),
        Err(ConditionedWindowError::ContextMismatch { index: 0 })
    ));
    assert!(matches!(
        prepare_conditioned_batch(context(), &input, 0.0),
        Err(ConditionedWindowError::InvalidPrecision)
    ));
    let duplicate: ExactObservationRow =
        ExactObservationRow::new(context(), input[2].observation_key(), 11, true, low, 3.0)?;
    assert!(matches!(
        prepare_conditioned_batch(context(), &[input[0], input[1], input[2], duplicate], 0.25),
        Err(ConditionedWindowError::DuplicateObservationKey { index: 3 })
    ));
    let extended: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
    let current: ConditionedSuffix<'_, '_> = ready(&extended, 0)?;
    let second: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&current)?;
    // With phase change H = 2^22/D, the normal equations give H²/69
    // and 2192 H²/49745. Both views must survive the changed population.
    assert_scale(
        &first,
        1,
        fact(
            0x3a71_1c2a_7fd5_941a,
            0x3a71_1c2a_7fd5_9419,
            0x3a71_1c2a_7fd5_941a,
            0x3717_e807_718f_59e8,
        ),
    )?;
    assert_scale(
        &second,
        2,
        fact(
            0x3a8a_02df_adec_3af8,
            0x3a8a_02df_adec_3af6,
            0x3a8a_02df_adec_3af7,
            0x3742_f579_7482_43f4,
        ),
    )?;
    for (fit, count, divisor) in [(&first, 3, 64.0_f64), (&second, 4, 121.0 / 16.0)] {
        let suffix: &ConditionedSuffix<'_, '_> = fit.suffix();
        assert_eq!(suffix.sample_count(), count);
        assert!(ptr::eq(
            suffix.parent().original_rows(),
            &raw const input[..count]
        ));
        assert!(ptr::eq(fit.newest_row(), &raw const input[count - 1]));
        assert_eq!(fit.exact_phase_anchor_numerator(), low);
        for (index, row) in input.iter().take(count).enumerate() {
            let point: &PreparedConditionedPoint<'_> =
                suffix.point(index).ok_or("missing retained row")?;
            assert!(ptr::eq(point.original_row(), row));
            let expected: f64 = if index < 2 { 1.0 } else { divisor };
            assert_eq!(point.variance_divisor().to_bits(), expected.to_bits());
        }
    }
    // The phase drop is exactly 1/1024 of a half-ns tick. Pairwise weighted
    // differences give −3/[1024(d+5)] before extension and
    // −8d/[1024(d²+18d+1)] afterwards. Bound −1/23552 and −121/397960
    // with adjacent binary64 values, independently of the fitted points.
    let earlier: ConditionedRateRatio = first.frequency_ratio();
    let later: ConditionedRateRatio = second.frequency_ratio();
    assert!(earlier.lower() <= f64::from_bits(0xbf06_42c8_590b_2165));
    assert!(earlier.upper() >= f64::from_bits(0xbf06_42c8_590b_2164));
    assert!(later.lower() <= f64::from_bits(0xbf33_ed1f_a24c_1262));
    assert!(later.upper() >= f64::from_bits(0xbf33_ed1f_a24c_1261));
    assert!(later.upper() < earlier.lower());
    assert_eq!(snapshot(&input), before);
    Ok(())
}

/// Three-point nonunit truth includes the retained local delta, not an absolute float.
/// # Errors
/// Propagates any real checked constructor or fit failure.
/// # Panics
/// Requires exact point recipe bits and rational enclosure facts.
#[test]
fn three_point_nonunit_exact_facts_and_lifting() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2],
        &[-MILLISECOND, 0, 3 * MILLISECOND],
        &[1.0, 1.0, 1.5],
    )?;
    let before = snapshot(&rows);
    let parent = prepared(&rows, 0.25)?;
    let suffix = ready(&parent, 0)?;
    let fit = fit_conditioned_suffix(&suffix)?;
    assert!(ptr::eq(fit.suffix(), &raw const suffix));
    assert_fit(&fit, THREE_POINT_NONUNIT);
    assert_eq!(snapshot(&rows), before);
    Ok(())
}

/// Negative response/rate is a healthy sign reversal, with the same weighted SSE.
/// # Errors
/// Propagates real preparation/suffix/fit failures.
/// # Panics
/// Requires reflected exact targets and independently frozen odd point behavior.
#[test]
fn negative_phase_and_rate_preserve_weighted_sse() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2],
        &[MILLISECOND, 0, -3 * MILLISECOND],
        &[1.0, 1.0, 1.5],
    )?;
    let parent = prepared(&rows, 0.25)?;
    let suffix = ready(&parent, 0)?;
    assert_fit(
        &fit_conditioned_suffix(&suffix)?,
        [
            reflected(THREE_POINT_NONUNIT[0]),
            reflected(THREE_POINT_NONUNIT[1]),
            THREE_POINT_NONUNIT[2],
            reflected(THREE_POINT_NONUNIT[3]),
            reflected(THREE_POINT_NONUNIT[4]),
            THREE_POINT_NONUNIT[5],
        ],
    );
    Ok(())
}

/// Suffix quality must preserve the full-population factors and original scales.
/// # Errors
/// Propagates any real preparation/suffix/fit failure.
/// # Panics
/// Requires original pointer/weight association and the independent nonunit result.
#[test]
fn suffix_preserves_full_population_quality_chart_and_rows() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2, 3, 4],
        &[0, 0, -MILLISECOND, 0, 3 * MILLISECOND],
        &[1.0, 1.0, 2.0, 2.0, 3.0],
    )?;
    let before = snapshot(&rows);
    let parent = prepared(&rows, 0.25)?;
    let suffix = ready(&parent, 2)?;
    assert!(ptr::eq(suffix.parent(), &raw const parent));
    assert_eq!(suffix.original_start(), 2);
    assert_eq!(suffix.sample_count(), 3);
    assert_eq!(suffix.parent().time_scale_exponent(), 2);
    assert_eq!(suffix.parent().phase_scale_exponent(), -7);
    for (local, expected) in [49.0_f64 / 16.0, 49.0 / 16.0, 121.0 / 16.0]
        .into_iter()
        .enumerate()
    {
        let point = suffix.point(local).ok_or("retained suffix point")?;
        assert!(ptr::eq(
            point,
            parent.point(local + 2).ok_or("parent point")?
        ));
        assert!(ptr::eq(point.original_row(), &raw const rows[local + 2]));
        assert!(ptr::eq(
            suffix.original_row(local).ok_or("original row")?,
            &raw const rows[local + 2]
        ));
        assert_eq!(point.variance_divisor().to_bits(), expected.to_bits());
    }
    let fit = fit_conditioned_suffix(&suffix)?;
    assert_fit(&fit, SUFFIX_RETAINS_FULL_CHART_AND_DIVISORS);
    assert_eq!(snapshot(&rows), before);
    Ok(())
}

/// True constant phases retain the exact huge anchor and canonical zero corrections.
/// # Errors
/// Propagates any real admission or fit failure.
/// # Panics
/// Requires every computed scalar to be positive zero without absolute phase conversion.
#[test]
fn huge_anchor_constant_phase_keeps_exact_anchor_and_zero_corrections() -> TestResult {
    for anchor in [i128::MIN, 0, i128::MAX] {
        let rows = seconds_rows(&[0, 1, 2], &[anchor; 3], &[1.0, 1.0, 1.5])?;
        let parent = prepared(&rows, 0.25)?;
        let suffix = ready(&parent, 0)?;
        let fit = fit_conditioned_suffix(&suffix)?;
        assert_fit(&fit, HUGE_ANCHOR_CONSTANT);
        assert_eq!(fit.exact_phase_anchor_numerator(), anchor);
        assert!(
            fields(&fit)
                .into_iter()
                .flatten()
                .all(|value| value.to_bits() == 0)
        );
        assert!(!format!("{fit:?}").contains(&anchor.to_string()) || anchor == 0);
    }
    Ok(())
}

/// A nonconstant response can have valid exact cancellation to zero covariance.
/// # Errors
/// Propagates any real preparation or fit failure.
/// # Panics
/// Requires the independent exact line/SSE enclosure and canonical zero rate.
#[test]
fn nonconstant_zero_covariance_is_not_point_underflow() -> TestResult {
    let rows = seconds_rows(&[0, 1, 2], &[0, DENOMINATOR, 0], &[1.0; 3])?;
    let parent = prepared(&rows, 0.25)?;
    let suffix = ready(&parent, 0)?;
    assert_fit(
        &fit_conditioned_suffix(&suffix)?,
        NONCONSTANT_ZERO_COVARIANCE,
    );
    Ok(())
}

/// Maximum population has an independently exact dyadic line and physical rate 1/2.
/// # Errors
/// Propagates checked fixture-index conversions or actual product errors.
/// # Panics
/// Requires all 64 rows and the six exact target/output facts.
#[test]
fn maximum_population_exact_dyadic_line() -> TestResult {
    let seconds: Vec<_> = (0_u64..64).collect();
    let phases: Vec<_> = (0_i128..64)
        .map(|index| (index - 63) * (DENOMINATOR / 2))
        .collect();
    let rows = seconds_rows(&seconds, &phases, &[1.0; 64])?;
    let parent = prepared(&rows, 0.25)?;
    let suffix = ready(&parent, 0)?;
    assert_eq!(suffix.sample_count(), 64);
    assert_fit(&fit_conditioned_suffix(&suffix)?, MAX_64_EXACT_DYADIC_LINE);
    Ok(())
}

/// A positive subnormal reciprocal is admitted while its zero centered product is exact.
/// # Errors
/// Propagates any real preparation/fit failure.
/// # Panics
/// Requires the actual uncapped divisor and the independent healthy exact line.
#[test]
fn one_legal_subnormal_precision_has_a_healthy_line() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2],
        &[-2 * DENOMINATOR, -DENOMINATOR, 0],
        &[1.0, LARGE_DISTANCE, 1.0],
    )?;
    let parent = prepared(&rows, 1.0)?;
    assert_eq!(
        parent
            .point(1)
            .ok_or("large-divisor point")?
            .variance_divisor()
            .to_bits(),
        LARGE_DIVISOR_BITS
    );
    let suffix = ready(&parent, 0)?;
    assert_fit(
        &fit_conditioned_suffix(&suffix)?,
        ONE_LEGAL_SUBNORMAL_PRECISION_LINEAR,
    );
    Ok(())
}

/// All suffix weights may be subnormal; original weighted SSE must retain their scale.
/// # Errors
/// Propagates any real preparation/suffix/fit failure.
/// # Panics
/// Requires both the exact line and distinct nonzero SSE common-divisor facts.
#[test]
fn all_large_divisor_suffixes_keep_original_sse_scale() -> TestResult {
    let cases = [
        (
            [0, 0, 0, -MILLISECOND, 0, 3 * MILLISECOND],
            ALL_LARGE_SUFFIX_NONZERO_SSE,
        ),
        (
            [
                -5 * DENOMINATOR,
                -4 * DENOMINATOR,
                -3 * DENOMINATOR,
                -2 * DENOMINATOR,
                -DENOMINATOR,
                0,
            ],
            ALL_LARGE_SUFFIX_EXACT_LINE,
        ),
    ];
    for (phases, expected) in cases {
        let rows = seconds_rows(
            &[0, 1, 2, 3, 4, 5],
            &phases,
            &[
                1.0,
                1.0,
                1.0,
                LARGE_DISTANCE,
                LARGE_DISTANCE,
                LARGE_DISTANCE,
            ],
        )?;
        let before = snapshot(&rows);
        let parent = prepared(&rows, 1.0)?;
        let suffix = ready(&parent, 3)?;
        for local in 0..3 {
            assert_eq!(
                suffix
                    .point(local)
                    .ok_or("large-q point")?
                    .variance_divisor()
                    .to_bits(),
                LARGE_DIVISOR_BITS
            );
        }
        assert_fit(&fit_conditioned_suffix(&suffix)?, expected);
        assert_eq!(snapshot(&rows), before);
    }
    Ok(())
}

/// Adjacent exact half ticks and tiny corrections survive an enormous original anchor.
/// # Errors
/// Propagates real row/preparation/suffix/fit failures.
/// # Panics
/// Requires exact anchor/pointer preservation and independent relative correction facts.
#[test]
fn huge_anchor_adjacent_half_ticks_keep_small_relative_correction() -> TestResult {
    let rows = rows(
        &[
            (u64::MAX - 1, false),
            (u64::MAX - 1, true),
            (u64::MAX, false),
        ],
        &[i128::MAX - 4, i128::MAX - 3, i128::MAX],
        &[1.0, 1.0, 1.5],
    )?;
    let before = snapshot(&rows);
    let parent = prepared(&rows, 0.25)?;
    assert_eq!(parent.time_scale_exponent(), -29);
    assert_eq!(parent.phase_scale_exponent(), -60);
    let suffix = ready(&parent, 0)?;
    let fit = fit_conditioned_suffix(&suffix)?;
    assert_fit(&fit, HUGE_ANCHOR_ADJACENT_HALF_TICKS);
    assert_eq!(fit.exact_phase_anchor_numerator(), i128::MAX);
    assert_eq!(snapshot(&rows), before);
    Ok(())
}

/// N1 conversion can hide exact curvature; N2's interval must preserve that error.
/// # Errors
/// Propagates actual checked constructor and fit failures.
/// # Panics
/// Requires computed zeros to enclose independently positive exact intercept and SSE.
#[test]
fn rounded_perfect_line_keeps_original_rational_curvature_in_error_bounds() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2],
        &[-DENOMINATOR, -DENOMINATOR / 2 + 1, 0],
        &[1.0; 3],
    )?;
    let parent = prepared(&rows, 0.25)?;
    assert_eq!(
        parent
            .point(1)
            .ok_or("middle point")?
            .normalized_phase()
            .to_bits(),
        (-0.5_f64).to_bits()
    );
    let suffix = ready(&parent, 0)?;
    let fit = fit_conditioned_suffix(&suffix)?;
    assert_fit(&fit, ROUNDED_LINE_WITH_EXACT_CURVATURE);
    assert!(fit.normalized_intercept().upper() > 0.0);
    assert!(fit.normalized_weighted_sse().upper() > 0.0);
    Ok(())
}

/// Every valid start retains the original parent, including empty/short suffixes.
/// # Errors
/// Propagates actual preparation/suffix admission errors.
/// # Panics
/// Requires exact counts, branch classification, actual row borrows and safe getters.
#[test]
fn suffix_range_short_results_and_all_getter_boundaries() -> TestResult {
    let rows = seconds_rows(&[0, 1, 2, 3, 4], &[0; 5], &[1.0; 5])?;
    let parent = prepared(&rows, 0.25)?;
    for start in 0..=5 {
        let outcome = prepare_conditioned_suffix(&parent, start)?;
        let (actual_parent, actual_start, count) = match &outcome {
            ConditionedSuffixOutcome::Ready(suffix) => {
                assert!(5 - start >= 3);
                for local in 0..suffix.sample_count() {
                    assert!(ptr::eq(
                        suffix.point(local).ok_or("ready point")?,
                        parent.point(start + local).ok_or("parent point")?
                    ));
                    assert!(ptr::eq(
                        suffix.original_row(local).ok_or("ready row")?,
                        &raw const rows[start + local]
                    ));
                }
                for index in [suffix.sample_count(), usize::MAX] {
                    assert!(suffix.point(index).is_none());
                    assert!(suffix.original_row(index).is_none());
                }
                (
                    suffix.parent(),
                    suffix.original_start(),
                    suffix.sample_count(),
                )
            }
            ConditionedSuffixOutcome::Insufficient(suffix) => {
                assert!(5 - start <= 2);
                for local in 0..suffix.sample_count() {
                    assert!(ptr::eq(
                        suffix.point(local).ok_or("short point")?,
                        parent.point(start + local).ok_or("parent point")?
                    ));
                    assert!(ptr::eq(
                        suffix.original_row(local).ok_or("short row")?,
                        &raw const rows[start + local]
                    ));
                }
                for index in [suffix.sample_count(), usize::MAX] {
                    assert!(suffix.point(index).is_none());
                    assert!(suffix.original_row(index).is_none());
                }
                (
                    suffix.parent(),
                    suffix.original_start(),
                    suffix.sample_count(),
                )
            }
        };
        assert!(ptr::eq(actual_parent, &raw const parent));
        assert_eq!(actual_start, start);
        assert_eq!(count, 5 - start);
        assert!(ptr::eq(actual_parent.newest_row(), &raw const rows[4]));
    }
    for start in [6, usize::MAX] {
        assert!(matches!(prepare_conditioned_suffix(&parent, start),
            Err(ConditionedFitError::SuffixRange { start: actual, count: 5 }) if actual == start));
    }
    Ok(())
}

/// Construct the independent tiny-geometry family using actual full-batch quality.
/// # Errors
/// Propagates checked raw row construction errors.
fn geometry_rows(tau: u64) -> TestResult<Vec<ExactObservationRow>> {
    seconds_rows(
        &[
            0,
            1,
            2,
            3,
            GEOMETRY_NEWEST_SECONDS - 2 * tau,
            GEOMETRY_NEWEST_SECONDS - tau,
            GEOMETRY_NEWEST_SECONDS,
        ],
        &[0; 7],
        &[
            1.0,
            1.0,
            1.0,
            1.0,
            LARGE_DISTANCE,
            LARGE_DISTANCE,
            LARGE_DISTANCE,
        ],
    )
}

/// A true arithmetic underflow, unresolved enclosure and healthy tiny neighbor differ.
/// # Errors
/// Propagates real raw/prepared/suffix errors or the healthy neighbor's fit error.
/// # Panics
/// Requires frozen stage/index/cause and no constant shortcut around geometry.
#[test]
fn frozen_tiny_geometry_underflow_unresolved_and_healthy_neighbors() -> TestResult {
    for tau in [512, 1024, 2048] {
        let rows = geometry_rows(tau)?;
        let before = snapshot(&rows);
        let parent = prepared(&rows, 1.0)?;
        assert_eq!(parent.time_scale_exponent(), 35);
        let suffix = ready(&parent, 4)?;
        match tau {
            512 => assert!(matches!(
                fit_conditioned_suffix(&suffix),
                Err(ConditionedFitError::Arithmetic {
                    stage: ConditionedFitStage::Geometry,
                    index: Some(4),
                    operation: ConditionedFitOperation::Multiply,
                    issue: ConditionedFitIssue::PointUnderflow,
                })
            )),
            1024 => assert!(matches!(
                fit_conditioned_suffix(&suffix),
                Err(ConditionedFitError::UnresolvedGeometry)
            )),
            _ => assert_fit(&fit_conditioned_suffix(&suffix)?, HUGE_ANCHOR_CONSTANT),
        }
        assert_eq!(snapshot(&rows), before);
    }
    Ok(())
}

/// A rounded common precision can induce a tiny nonzero centered product underflow.
/// # Errors
/// Propagates actual row/prepared/suffix admission errors.
/// # Panics
/// Requires the independently predicted geometry refusal before any response product.
#[test]
fn nondyadic_subnormal_precision_reports_original_geometry_index() -> TestResult {
    for phases in [[0; 7], [0, 0, 0, 0, 8 * DENOMINATOR, 0, 0]] {
        let rows = seconds_rows(
            &[0, 1, 2, 3, 4, 5, 6],
            &phases,
            &[1.0, 1.0, 1.0, 1.0, 1e154, 1e154, 1e154],
        )?;
        let before = snapshot(&rows);
        let parent = prepared(&rows, 1.0)?;
        let suffix = ready(&parent, 4)?;
        assert!(matches!(
            fit_conditioned_suffix(&suffix),
            Err(ConditionedFitError::Arithmetic {
                stage: ConditionedFitStage::Geometry,
                index: Some(5),
                operation: ConditionedFitOperation::Multiply,
                issue: ConditionedFitIssue::PointUnderflow,
            })
        ));
        assert_eq!(snapshot(&rows), before);
    }
    Ok(())
}

/// A late nonzero SSE lifting underflow must return no partial published fit.
/// # Errors
/// Propagates actual preparation and suffix failures.
/// # Panics
/// Requires the independently frozen late stage and unchanged original caller data.
#[test]
fn late_sse_lifting_underflow_is_atomic() -> TestResult {
    let rows = seconds_rows(
        &[0, 1, 2, 3, 4, 5],
        &[0, 0, 0, -1, 0, 3],
        &[
            1.0,
            1.0,
            1.0,
            LARGE_DISTANCE,
            LARGE_DISTANCE,
            LARGE_DISTANCE,
        ],
    )?;
    let before = snapshot(&rows);
    let parent = prepared(&rows, 1.0)?;
    assert_eq!(parent.phase_scale_exponent(), -60);
    let suffix = ready(&parent, 3)?;
    assert!(matches!(
        fit_conditioned_suffix(&suffix),
        Err(ConditionedFitError::Arithmetic {
            stage: ConditionedFitStage::SseLifting,
            index: None,
            operation: ConditionedFitOperation::Multiply,
            issue: ConditionedFitIssue::PointUnderflow,
        })
    ));
    assert_eq!(snapshot(&rows), before);
    Ok(())
}

// Frozen scalar tables. Six entries are normalized a/b/S followed by lifted a/b/S.
/// Independent exact target brackets and rounded bits: `three_point_nonunit`.
const THREE_POINT_NONUNIT: [ScalarFact; 6] = [
    fact(
        0xbfbd_208a_5a91_2e34,
        0xbfbd_208a_5a91_2e32,
        0xbfbd_208a_5a91_2e31,
        0x3c83_24a2_ee05_ea9d,
    ),
    fact(
        0x3fdb_4e81_b4e8_1b4f,
        0x3fdb_4e81_b4e8_1b4e,
        0x3fdb_4e81_b4e8_1b4f,
        0x3c7f_92c5_f92c_5f93,
    ),
    fact(
        0x3f7d_d37f_5698_c2c2,
        0x3f7d_d37f_5698_c2c2,
        0x3f7d_d37f_5698_c2c3,
        0x3c04_2eea_9f5d_876b,
    ),
    fact(
        0xbf4d_208a_5a91_2e34,
        0xbf4d_208a_5a91_2e32,
        0xbf4d_208a_5a91_2e31,
        0x3c13_24a2_ee05_ea9d,
    ),
    fact(
        0x3f5b_4e81_b4e8_1b4f,
        0x3f5b_4e81_b4e8_1b4e,
        0x3f5b_4e81_b4e8_1b4f,
        0x3bff_92c5_f92c_5f93,
    ),
    fact(
        0x3e9d_d37f_5698_c2c2,
        0x3e9d_d37f_5698_c2c2,
        0x3e9d_d37f_5698_c2c3,
        0x3b24_2eea_9f5d_876b,
    ),
];

/// Independent exact target brackets and rounded bits: `suffix_retains_full_chart_and_divisors`.
const SUFFIX_RETAINS_FULL_CHART_AND_DIVISORS: [ScalarFact; 6] = [
    fact(
        0xbfb5_aa90_e1cb_77e0,
        0xbfb5_aa90_e1cb_77df,
        0xbfb5_aa90_e1cb_77de,
        0x3c76_50bb_d584_9aef,
    ),
    fact(
        0x3fed_8b7f_bf89_d202,
        0x3fed_8b7f_bf89_d201,
        0x3fed_8b7f_bf89_d202,
        0x3c9f_c4e9_0080_ec5c,
    ),
    fact(
        0x3f67_7842_a078_3488,
        0x3f67_7842_a078_3487,
        0x3f67_7842_a078_3488,
        0x3bac_f583_35c0_51d2,
    ),
    fact(
        0xbf45_aa90_e1cb_77e0,
        0xbf45_aa90_e1cb_77df,
        0xbf45_aa90_e1cb_77de,
        0x3c06_50bb_d584_9aef,
    ),
    fact(
        0x3f5d_8b7f_bf89_d202,
        0x3f5d_8b7f_bf89_d201,
        0x3f5d_8b7f_bf89_d202,
        0x3c0f_c4e9_0080_ec5c,
    ),
    fact(
        0x3e87_7842_a078_3488,
        0x3e87_7842_a078_3487,
        0x3e87_7842_a078_3488,
        0x3acc_f583_35c0_51d2,
    ),
];

/// Independent exact target brackets and rounded bits: `nonconstant_zero_covariance`.
const NONCONSTANT_ZERO_COVARIANCE: [ScalarFact; 6] = [
    fact(
        0x3fd5_5555_5555_5555,
        0x3fd5_5555_5555_5555,
        0x3fd5_5555_5555_5556,
        0x3c75_5555_5555_5556,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3fe5_5555_5555_5556,
        0x3fe5_5555_5555_5555,
        0x3fe5_5555_5555_5556,
        0x3c95_5555_5555_5556,
    ),
    fact(
        0x3fd5_5555_5555_5555,
        0x3fd5_5555_5555_5555,
        0x3fd5_5555_5555_5556,
        0x3c75_5555_5555_5556,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3fe5_5555_5555_5556,
        0x3fe5_5555_5555_5555,
        0x3fe5_5555_5555_5556,
        0x3c95_5555_5555_5556,
    ),
];

/// Independent exact target brackets and rounded bits: `huge_anchor_constant`.
const HUGE_ANCHOR_CONSTANT: [ScalarFact; 6] = [
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
];

/// Independent exact target brackets and rounded bits: `max_64_exact_dyadic_line`.
const MAX_64_EXACT_DYADIC_LINE: [ScalarFact; 6] = [
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3fe0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
];

/// Independent exact target brackets and rounded bits: `one_legal_subnormal_precision_linear`.
const ONE_LEGAL_SUBNORMAL_PRECISION_LINEAR: [ScalarFact; 6] = [
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
];

/// Independent exact target brackets and rounded bits: `all_large_suffix_nonzero_sse`.
const ALL_LARGE_SUFFIX_NONZERO_SSE: [ScalarFact; 6] = [
    fact(
        0xbfa5_d867_c3ec_e2a8,
        0xbfa5_d867_c3ec_e2a6,
        0xbfa5_d867_c3ec_e2a5,
        0x3c76_5b7a_3284_6ff6,
    ),
    fact(
        0x4000_624d_d2f1_aa00,
        0x4000_624d_d2f1_a9fb,
        0x4000_624d_d2f1_a9fc,
        0x3ce0_624d_d2f1_a9fc,
    ),
    fact(
        0x0000_0b2f_4fc0_7949,
        0x0000_0b2f_4fc0_7949,
        0x0000_0b2f_4fc0_794a,
        0x0000_0000_0000_0001,
    ),
    fact(
        0xbf35_d867_c3ec_e2a8,
        0xbf35_d867_c3ec_e2a6,
        0xbf35_d867_c3ec_e2a5,
        0x3c06_5b7a_3284_6ff6,
    ),
    fact(
        0x3f60_624d_d2f1_aa00,
        0x3f60_624d_d2f1_a9fb,
        0x3f60_624d_d2f1_a9fc,
        0x3c40_624d_d2f1_a9fc,
    ),
    fact(
        0x0000_0000_2cbd_3f02,
        0x0000_0000_2cbd_3f01,
        0x0000_0000_2cbd_3f02,
        0x0000_0000_0000_0001,
    ),
];

/// Independent exact target brackets and rounded bits: `all_large_suffix_exact_line`.
const ALL_LARGE_SUFFIX_EXACT_LINE: [ScalarFact; 6] = [
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
];

/// Independent exact target brackets and rounded bits: `huge_anchor_adjacent_half_ticks`.
const HUGE_ANCHOR_ADJACENT_HALF_TICKS: [ScalarFact; 6] = [
    fact(
        0xbfbe_8abf_d59a_6104,
        0xbfbe_8abf_d59a_6109,
        0xbfbe_8abf_d59a_6108,
        0x3c91_69f3_0725_cf16,
    ),
    fact(
        0x3fea_aaaa_aaaa_aaab,
        0x3fea_aaaa_aaaa_aaaa,
        0x3fea_aaaa_aaaa_aaab,
        0x3c85_5555_5555_5556,
    ),
    fact(
        0x3f80_65a8_ba82_0342,
        0x3f80_65a8_ba82_0343,
        0x3f80_65a8_ba82_0344,
        0x3c43_9b13_8cca_fd21,
    ),
    fact(
        0xbbfe_8abf_d59a_6104,
        0xbbfe_8abf_d59a_6109,
        0xbbfe_8abf_d59a_6108,
        0x38d1_69f3_0725_cf16,
    ),
    fact(
        0x3dfa_aaaa_aaaa_aaab,
        0x3dfa_aaaa_aaaa_aaaa,
        0x3dfa_aaaa_aaaa_aaab,
        0x3a95_5555_5555_5556,
    ),
    fact(
        0x3800_65a8_ba82_0342,
        0x3800_65a8_ba82_0343,
        0x3800_65a8_ba82_0344,
        0x34c3_9b13_8cca_fd21,
    ),
];

/// Independent exact target brackets and rounded bits: `rounded_line_with_exact_curvature`.
const ROUNDED_LINE_WITH_EXACT_CURVATURE: [ScalarFact; 6] = [
    fact(
        0x0000_0000_0000_0000,
        0x3be6_e80f_e033_c8c6,
        0x3be6_e80f_e033_c8c7,
        0x3be6_e80f_e033_c8c7,
    ),
    fact(
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x3808_987d_17c3_04e4,
        0x3808_987d_17c3_04e5,
        0x3808_987d_17c3_04e5,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x3be6_e80f_e033_c8c6,
        0x3be6_e80f_e033_c8c7,
        0x3be6_e80f_e033_c8c7,
    ),
    fact(
        0x3fe0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
        0x3fe0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ),
    fact(
        0x0000_0000_0000_0000,
        0x3808_987d_17c3_04e4,
        0x3808_987d_17c3_04e5,
        0x3808_987d_17c3_04e5,
    ),
];

/// Compare the public view with frozen point and rational facts. Separately
/// require the outward hull of the original lifted endpoints, including the
/// exact zero and identity cases. Degrees are small exact fixture integers.
/// # Errors
/// Propagate unexpected refusal of a healthy fit or invalid fixture count.
/// # Panics
/// Require original fit identity, units, bounds and redacted diagnostics.
fn assert_scale(fit: &ConditionedFit<'_, '_, '_>, degrees: usize, truth: ScalarFact) -> TestResult {
    let scale: ConditionedResidualScale<'_, '_, '_, '_> = fit.residual_scale()?;
    assert!(ptr::eq(scale.fit(), fit));
    assert_eq!(scale.degrees_of_freedom(), degrees);
    assert_eq!(format!("{scale:?}"), "ConditionedResidualScale { .. }");
    let point: f64 = scale.value();
    let lower: f64 = scale.lower();
    let upper: f64 = scale.upper();
    assert_scalar([point, lower, upper, scale.absolute_error()], truth);
    let original: ConditionedWeightedSecondsSquared = fit.weighted_seconds_squared();
    let divisor: f64 = f64::from(u8::try_from(degrees)?);
    for (source, result, left) in [
        (original.lower(), lower, true),
        (original.upper(), upper, false),
    ] {
        let rounded: f64 = source / divisor;
        let bound: f64 = if source == 0.0 || degrees == 1 || source.to_bits() == divisor.to_bits() {
            rounded
        } else if left {
            rounded.next_down().max(0.0)
        } else {
            rounded.next_up()
        };
        assert_eq!(result.to_bits(), bound.to_bits());
    }
    let mut radius: f64 = 0.0;
    for (high, low) in [(point, lower), (upper, point)] {
        let gap: f64 = high - low;
        let outward: f64 = if gap == 0.0 || low == 0.0 {
            gap
        } else {
            gap.next_up()
        };
        radius = radius.max(outward);
    }
    assert_eq!(scale.absolute_error().to_bits(), radius.to_bits());
    Ok(())
}

/// The four retained rows have residuals [+1,-1,-1,+1] seconds.
/// Their original divisors are four. Trimming and preparing again yields
/// unit divisors instead. Only the suffix contributes degrees of freedom.
/// # Errors
/// Preserve unexpected fit, row and scale failures.
/// # Panics
/// Require distinct weights, unchanged source and the same first fit on reuse.
#[test]
fn conditioned_residual_scale_uses_original_suffix() -> TestResult {
    let pulse: i128 = -2 * DENOMINATOR;
    let input: Vec<ExactObservationRow> = seconds_rows(
        &[0, 1, 2, 3, 4],
        &[0, 0, pulse, pulse, 0],
        &[1.0, 2.25, 2.25, 2.25, 2.25],
    )?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
    let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 1)?;
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
    let half: u64 = 0.5_f64.to_bits();
    let two: u64 = 2.0_f64.to_bits();
    assert_eq!(
        fit.normalized_weighted_sse().value().to_bits(),
        0.25_f64.to_bits()
    );
    assert_eq!(
        fit.weighted_seconds_squared().value().to_bits(),
        1.0_f64.to_bits()
    );
    assert_scale(&fit, 2, fact(half, half, half, 0))?;
    let trimmed: PreparedConditionedBatch<'_> = prepared(&input[1..], 0.25)?;
    let rebuilt: ConditionedSuffix<'_, '_> = ready(&trimmed, 0)?;
    assert_scale(
        &fit_conditioned_suffix(&rebuilt)?,
        2,
        fact(two, two, two, 0),
    )?;
    assert_scale(&fit, 2, fact(half, half, half, 0))?;
    assert_eq!(before, snapshot(&input));
    Ok(())
}

/// For amplitude m/2^27 and divisor 2^1024 - 2^972, the exact
/// scale is m²/[32(1 - 2^-52)] smallest subnormals. The separate
/// lift rounds first. At m=9 a single rounding would give three.
/// # Errors
/// Preserve unexpected failures at other operations and stages.
/// # Panics
/// Require first loss, ties-to-even neighbors and immutable fit/rows.
#[test]
fn conditioned_residual_scale_refuses_positive_zero_loss() -> TestResult {
    for (m, bits, truth) in [
        (2_i128, 0, None),
        (4, 1, None),
        (5, 2, Some(fact(1, 0, 1, 1))),
        (7, 3, Some(fact(2, 1, 2, 1))),
        (9, 5, Some(fact(2, 2, 3, 1))),
    ] {
        let pulse: i128 = -m * (DENOMINATOR >> 27);
        let input: Vec<ExactObservationRow> = seconds_rows(
            &[0, 1, 2, 3, 4],
            &[0, 0, pulse, pulse, 0],
            &[
                1.0,
                LARGE_DISTANCE,
                LARGE_DISTANCE,
                LARGE_DISTANCE,
                LARGE_DISTANCE,
            ],
        )?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 1)?;
        let result: Result<ConditionedFit<'_, '_, '_>, ConditionedFitError> =
            fit_conditioned_suffix(&suffix);
        if m == 2 {
            assert!(matches!(
                result,
                Err(ConditionedFitError::Arithmetic {
                    stage: ConditionedFitStage::SseLifting,
                    index: None,
                    operation: ConditionedFitOperation::Multiply,
                    issue: ConditionedFitIssue::PointUnderflow,
                })
            ));
        } else {
            let fit: ConditionedFit<'_, '_, '_> = result?;
            let original: [[u64; 4]; 6] = fields(&fit).map(|row| row.map(f64::to_bits));
            assert_eq!(fit.weighted_seconds_squared().value().to_bits(), bits);
            if let Some(expected) = truth {
                assert_scale(&fit, 2, expected)?;
            } else {
                assert!(matches!(
                    fit.residual_scale(),
                    Err(ConditionedFitError::Arithmetic {
                        stage: ConditionedFitStage::ResidualScale,
                        index: None,
                        operation: ConditionedFitOperation::Divide,
                        issue: ConditionedFitIssue::PointUnderflow,
                    })
                ));
            }
            assert_eq!(fields(&fit).map(|row| row.map(f64::to_bits)), original);
            assert!(ptr::eq(fit.suffix(), &raw const suffix));
        }
        assert_eq!(before, snapshot(&input));
    }
    Ok(())
}

/// Symmetric pulses have zero slope. Exact inverse-divisor means leave
/// 5/7 weighted SSE for the singleton and 64 for the repeated pattern.
/// A perturbation of one phase unit carries 4/(15 D²) scale even when
/// every rounded residual vanishes.
/// # Errors
/// Propagate actual checked fixture and fitting refusals.
/// # Panics
/// Require direct division, independent exact containment and the full bound.
#[test]
fn conditioned_residual_scale_encloses_rounded_and_exact_trajectories() -> TestResult {
    let d: i128 = DENOMINATOR;
    let input: Vec<ExactObservationRow> = seconds_rows(
        &[0, 1, 2, 3, 4],
        &[0, 0, d, 0, 0],
        &[1.0, 1.5, 1.0, 1.5, 1.0],
    )?;
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
    let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 0)?;
    // Direct division of rounded 5/7 differs by one ulp from multiplying by 1/3.
    assert_scale(
        &fit_conditioned_suffix(&suffix)?,
        3,
        fact(
            0x3fce_79e7_9e79_e79f,
            0x3fce_79e7_9e79_e79e,
            0x3fce_79e7_9e79_e79f,
            0x3c70_c30c_30c3_0c31,
        ),
    )?;
    for (delta, truth) in [
        (0, fact(0, 0, 0, 0)),
        (
            1,
            fact(
                0,
                0x37f3_ad30_dfcf_371d,
                0x37f3_ad30_dfcf_371e,
                0x37f3_ad30_dfcf_371e,
            ),
        ),
    ] {
        let line: Vec<ExactObservationRow> = seconds_rows(
            &[0, 1, 2, 3, 4],
            &[-d, -3 * d / 4, -d / 2 + delta, -d / 4, 0],
            &[1.0; 5],
        )?;
        let chart: PreparedConditionedBatch<'_> = prepared(&line, 0.25)?;
        let full: ConditionedSuffix<'_, '_> = ready(&chart, 0)?;
        assert_scale(&fit_conditioned_suffix(&full)?, 3, truth)?;
    }
    let times: Vec<u64> = (0..64).collect();
    let phases: Vec<i128> = [0, -2 * d, -2 * d, 0].repeat(16);
    let maximum: Vec<ExactObservationRow> = seconds_rows(&times, &phases, &[1.0; 64])?;
    let chart: PreparedConditionedBatch<'_> = prepared(&maximum, 0.25)?;
    let full: ConditionedSuffix<'_, '_> = ready(&chart, 0)?;
    assert_scale(
        &fit_conditioned_suffix(&full)?,
        62,
        fact(
            0x3ff0_8421_0842_1084,
            0x3ff0_8421_0842_1084,
            0x3ff0_8421_0842_1085,
            0x3c80_8421_0842_1085,
        ),
    )?;
    Ok(())
}

/// Check both published statistics and their ties to the actual retained owners.
/// # Errors
/// Propagate unexpected arithmetic failures without replacing their cause.
/// # Panics
/// Require unit-specific point bits, two-sided containment and redacted outputs.
fn assert_pair(
    scale: &ConditionedResidualScale<'_, '_, '_, '_>,
    expected: [ScalarFact; 2],
) -> TestResult {
    let pair: ConditionedStandardErrors<'_, '_, '_, '_, '_> = scale.standard_errors()?;
    assert!(ptr::eq(pair.scale(), scale));
    assert!(ptr::eq(pair.scale().fit(), scale.fit()));
    assert_eq!(format!("{pair:?}"), "ConditionedStandardErrors { .. }");
    assert_error_bounds(pair.rate(), pair.phase(), expected);
    Ok(())
}

/// Compare the two typed coefficient errors from either public consumer.
/// # Panics
/// Require the frozen points, exact targets, outward radii and redaction.
fn assert_error_bounds(
    slope: ConditionedRateStandardError,
    intercept: ConditionedPhaseStandardError,
    expected: [ScalarFact; 2],
) {
    assert_eq!(format!("{slope:?}"), "ConditionedRateStandardError { .. }");
    assert_eq!(
        format!("{intercept:?}"),
        "ConditionedPhaseStandardError { .. }"
    );
    let actual: [[f64; 4]; 2] = [
        [
            slope.value(),
            slope.lower(),
            slope.upper(),
            slope.absolute_error(),
        ],
        [
            intercept.value(),
            intercept.lower(),
            intercept.upper(),
            intercept.absolute_error(),
        ],
    ];
    for (fields, truth) in actual.into_iter().zip(expected) {
        assert_scalar(fields, truth);
        let [point, lower, upper, radius] = fields;
        assert!(fields.iter().all(|value| !value.is_sign_negative()));
        let mut bound: f64 = 0.0;
        for (high, low) in [(point, lower), (upper, point)] {
            let gap: f64 = high - low;
            bound = bound.max(if gap == 0.0 || low == 0.0 {
                gap
            } else {
                gap.next_up()
            });
        }
        assert_eq!(radius.to_bits(), bound.to_bits());
    }
}

/// Invert the two-column normal matrix independently. With weights q=1/d,
/// determinant W*sum(q*x²)-sum(q*x)² and fitted scale s, the squared errors
/// are s times (W, sum(q*x²)) divided by that determinant. The one-second
/// pulse gives (36/81,80/81) on the original suffix and (27/81,45/81) on
/// a rebuilt chart. Using unrounded slope variance changes the latter phase.
/// # Errors
/// Preserve row, fit, scale and statistic failures.
/// # Panics
/// Require both nonuniform charts and invariance under common weight scaling.
#[test]
fn conditioned_standard_errors_use_original_geometry() -> TestResult {
    let input: Vec<ExactObservationRow> = seconds_rows(
        &[0, 1, 2, 3],
        &[0, 0, DENOMINATOR, 0],
        &[1.0, 2.0, 2.0, 3.0],
    )?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
    let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 1)?;
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
    let scale: ConditionedResidualScale<'_, '_, '_, '_> = fit.residual_scale()?;
    let kept: [ScalarFact; 2] = [
        fact(
            0x3fe5_5555_5555_5555,
            0x3fe5_5555_5555_5555,
            0x3fe5_5555_5555_5556,
            0x3c85_5555_5555_5556,
        ),
        fact(
            0x3fef_cd46_69f1_b2f1,
            0x3fef_cd46_69f1_b2f1,
            0x3fef_cd46_69f1_b2f2,
            0x3c85_f16f_0558_0295,
        ),
    ];
    assert_pair(&scale, kept)?;
    let fresh: PreparedConditionedBatch<'_> = prepared(&input[1..], 1.0)?;
    let full: ConditionedSuffix<'_, '_> = ready(&fresh, 0)?;
    let refit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&full)?;
    for (index, divisor) in [1.0_f64, 1.0, 4.0].into_iter().enumerate() {
        assert_eq!(
            suffix
                .point(index)
                .ok_or("original point")?
                .variance_divisor()
                .to_bits(),
            divisor.to_bits()
        );
        assert_eq!(
            full.point(index)
                .ok_or("fresh point")?
                .variance_divisor()
                .to_bits(),
            1.0_f64.to_bits()
        );
    }
    assert_pair(
        &refit.residual_scale()?,
        [
            fact(
                0x3fe2_79a7_4590_331d,
                0x3fe2_79a7_4590_331c,
                0x3fe2_79a7_4590_331d,
                0x3c96_5bce_0fc3_6a0a,
            ),
            fact(
                0x3fe7_d9f4_cf75_4636,
                0x3fe7_d9f4_cf75_4635,
                0x3fe7_d9f4_cf75_4636,
                0x3c9f_c576_5dfe_ff09,
            ),
        ],
    )?;
    assert_pair(&scale, kept)?;
    assert_eq!(snapshot(&input), before);
    // Common scaling changes s, W and V together. Errors are sqrt(2/5), sqrt(7/5).
    let pulse: i128 = -2 * DENOMINATOR;
    let uniform: Vec<ExactObservationRow> = seconds_rows(
        &[0, 1, 2, 3, 4],
        &[0, 0, pulse, pulse, 0],
        &[1.0, 2.25, 2.25, 2.25, 2.25],
    )?;
    let expected: [ScalarFact; 2] = [
        fact(
            0x3fe4_3d13_6248_490f,
            0x3fe4_3d13_6248_490e,
            0x3fe4_3d13_6248_490f,
            0x3c72_648b_b498_6143,
        ),
        fact(
            0x3ff2_ee73_dadc_9b57,
            0x3ff2_ee73_dadc_9b57,
            0x3ff2_ee73_dadc_9b58,
            0x3c7f_2752_3304_0130,
        ),
    ];
    for (start, rows, residual) in [(1, &uniform[..], 0.5_f64), (0, &uniform[1..], 2.0)] {
        let chart: PreparedConditionedBatch<'_> = prepared(rows, 0.25)?;
        let selected: ConditionedSuffix<'_, '_> = ready(&chart, start)?;
        let line: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&selected)?;
        let original: ConditionedResidualScale<'_, '_, '_, '_> = line.residual_scale()?;
        assert_eq!(original.value().to_bits(), residual.to_bits());
        assert_pair(&original, expected)?;
    }
    Ok(())
}

/// Verify that not even a valid rate escapes a later phase refusal.
/// # Panics
/// Require exactly the aggregate refusal and an unchanged original scale and fit.
fn assert_pair_refused(
    scale: &ConditionedResidualScale<'_, '_, '_, '_>,
    stage: ConditionedFitStage,
    operation: ConditionedFitOperation,
    issue: ConditionedFitIssue,
) {
    let fit: &ConditionedFit<'_, '_, '_> = scale.fit();
    let before: [[f64; 4]; 6] = fields(fit);
    let snapshot = || -> (usize, [u64; 4]) {
        (
            scale.degrees_of_freedom(),
            [
                scale.value(),
                scale.lower(),
                scale.upper(),
                scale.absolute_error(),
            ]
            .map(f64::to_bits),
        )
    };
    let original: (usize, [u64; 4]) = snapshot();
    assert_eq!(
        scale.standard_errors().err(),
        Some(ConditionedFitError::Arithmetic {
            stage,
            index: None,
            operation,
            issue
        })
    );
    assert!(ptr::eq(fit, scale.fit()));
    assert_eq!(snapshot(), original);
    for (prior, after) in before.into_iter().zip(fields(fit)) {
        assert_eq!(prior.map(f64::to_bits), after.map(f64::to_bits));
    }
}

/// Two unit weights surround a zero-sum pulse on three tiny weights.
/// For amplitude m/2^28, the lifted sum rounds 3m²/32 in units of the
/// smallest subnormal. At m=11 the rate quotient ties to zero. With
/// quarter-second spacing m=6 instead loses the phase base after a valid rate.
/// # Errors
/// Keep earlier fit and scale failures distinguishable.
/// # Panics
/// Require the right stage and neighboring successful coefficient pairs.
#[test]
fn conditioned_standard_errors_preserve_scale_on_refusal() -> TestResult {
    use ConditionedFitStage::{PhaseStandardError, RateStandardError};
    let large: f64 = LARGE_DISTANCE;
    for (step, m, bits, stage, healthy) in [
        (1_000_000_000_u64, 10_i128, 3, RateStandardError, None),
        (1_000_000_000, 11, 4, RateStandardError, None),
        (
            1_000_000_000,
            12,
            5,
            RateStandardError,
            Some([
                fact(
                    0x1e60_0000_0000_0000,
                    0x1e58_0000_0000_0000,
                    0x1e58_0000_0000_0001,
                    0x1e3f_ffff_ffff_fffd,
                ),
                fact(
                    0x1e73_988e_1409_212e,
                    0x1e70_f876_ccdf_6cd9,
                    0x1e70_f876_ccdf_6cda,
                    0x1e45_00ba_394d_a2a1,
                ),
            ]),
        ),
        (250_000_000, 6, 1, PhaseStandardError, None),
        (
            250_000_000,
            7,
            2,
            PhaseStandardError,
            Some([
                fact(
                    0x1e70_0000_0000_0000,
                    0x1e6c_0000_0000_0000,
                    0x1e6c_0000_0000_0001,
                    0x1e3f_ffff_ffff_fff9,
                ),
                fact(
                    0x1e66_a09e_667f_3bcd,
                    0x1e63_cc8a_99af_5453,
                    0x1e63_cc8a_99af_5454,
                    0x1e36_a09e_667f_3bcc,
                ),
            ]),
        ),
    ] {
        let c: i128 = m * (DENOMINATOR >> 28);
        let refs: [(u64, bool); 5] = [0, 1, 2, 3, 4].map(|i| (i * step, false));
        let input: Vec<ExactObservationRow> = rows(
            &refs,
            &[0, c, -2 * c, c, 0],
            &[1.0, large, large, large, 1.0],
        )?;
        let chart: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
        let full: ConditionedSuffix<'_, '_> = ready(&chart, 0)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&full)?;
        let scale: ConditionedResidualScale<'_, '_, '_, '_> = fit.residual_scale()?;
        assert_eq!(scale.value().to_bits(), bits);
        match healthy {
            Some(truth) => assert_pair(&scale, truth)?,
            None => assert_pair_refused(
                &scale,
                stage,
                ConditionedFitOperation::Divide,
                ConditionedFitIssue::PointUnderflow,
            ),
        }
    }
    Ok(())
}

/// With common tiny weight q, centered physical geometry is 5*q*h².
/// At 9 ns the point is lost. At 10 and 16 ns the point survives
/// but the lower endpoint reaches zero. At 17 ns both are positive.
/// # Errors
/// Preserve any unexpected normalization or evaluation refusal.
/// # Panics
/// Require the positive denominator margin independently of a finite point.
#[test]
fn conditioned_standard_errors_require_positive_geometry_margin() -> TestResult {
    use ConditionedFitIssue::{NonPositiveDenominator, PointUnderflow};
    use ConditionedFitOperation::{Divide, Multiply};
    let pulse: i128 = -2 * DENOMINATOR;
    let large: f64 = LARGE_DISTANCE;
    for (step, refusal) in [
        (9_u64, Some((Multiply, PointUnderflow))),
        (10, Some((Divide, NonPositiveDenominator))),
        (16, Some((Divide, NonPositiveDenominator))),
        (17, None),
    ] {
        let refs: [(u64, bool); 5] = [0, 1, 2, 3, 4].map(|i| (i * step, false));
        let input: Vec<ExactObservationRow> = rows(
            &refs,
            &[0, 0, pulse, pulse, 0],
            &[1.0, large, large, large, large],
        )?;
        let chart: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&chart, 1)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        let scale: ConditionedResidualScale<'_, '_, '_, '_> = fit.residual_scale()?;
        assert_eq!(scale.value().to_bits(), 0x0008_0000_0000_0000);
        match refusal {
            Some((operation, issue)) => assert_pair_refused(
                &scale,
                ConditionedFitStage::RateStandardError,
                operation,
                issue,
            ),
            None => assert_pair(
                &scale,
                [
                    fact(
                        0x4180_0000_0000_0000,
                        0x4181_bd6a_14b8_c349,
                        0x4181_bd6a_14b8_c34a,
                        0x414b_d6a1_4b8c_3492,
                    ),
                    fact(
                        0x3ff1_c297_1cef_2ace,
                        0x3ff2_ee73_dadc_9b57,
                        0x3ff2_ee73_dadc_9b58,
                        0x3fb2_bdcb_ded7_0892,
                    ),
                ],
            )?,
        }
    }
    Ok(())
}

/// A one-unit departure in the exact numerator leaves the point line unchanged.
/// Its exact squared errors are 2/(75 D²) and 4/(25 D²). Check both signs,
/// exact collinearity and the 64-row symmetric population separately.
/// # Errors
/// Preserve earlier producer and estimator failures.
/// # Panics
/// Reject a point-zero shortcut or a changed population denominator.
#[test]
fn conditioned_standard_errors_enclose_lost_curvature() -> TestResult {
    let d: i128 = DENOMINATOR;
    for delta in [-1_i128, 0, 1] {
        let input: Vec<ExactObservationRow> = seconds_rows(
            &[0, 1, 2, 3, 4],
            &[-d, -3 * d / 4, -d / 2 + delta, -d / 4, 0],
            &[1.0; 5],
        )?;
        let chart: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let full: ConditionedSuffix<'_, '_> = ready(&chart, 0)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&full)?;
        let expected: [ScalarFact; 2] = if delta == 0 {
            [fact(0, 0, 0, 0); 2]
        } else {
            [
                fact(
                    0,
                    0x3bd6_7195_7aa2_c4d6,
                    0x3bd6_7195_7aa2_c4d7,
                    0x3bd6_7195_7aa2_c4d7,
                ),
                fact(
                    0,
                    0x3beb_7cdf_d9d7_bdba,
                    0x3beb_7cdf_d9d7_bdbb,
                    0x3beb_7cdf_d9d7_bdbb,
                ),
            ]
        };
        assert_pair(&fit.residual_scale()?, expected)?;
    }
    let times: Vec<u64> = (0..64).collect();
    let phases: Vec<i128> = [0, -2 * d, -2 * d, 0].repeat(16);
    let maximum: Vec<ExactObservationRow> = seconds_rows(&times, &phases, &[1.0; 64])?;
    let chart: PreparedConditionedBatch<'_> = prepared(&maximum, 0.25)?;
    let full: ConditionedSuffix<'_, '_> = ready(&chart, 0)?;
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&full)?;
    assert_pair(
        &fit.residual_scale()?,
        [
            fact(
                0x3f7c_28e1_08da_d55d,
                0x3f7c_28e1_08da_d55d,
                0x3f7c_28e1_08da_d55e,
                0x3bde_6031_de34_a0a7,
            ),
            fact(
                0x3fd0_113d_fbad_4bc4,
                0x3fd0_113d_fbad_4bc4,
                0x3fd0_113d_fbad_4bc5,
                0x3c77_30b3_dcdf_8d50,
            ),
        ],
    )
}

/// Check the decision (start, length) and (decision, fitted) runs on one borrowed fit.
/// # Errors
/// Propagate unexpected refusal of the run calculation.
/// # Panics
/// Require the same fit, unchanged published bits and a redacted report even on equality.
fn assert_runs(
    fit: &ConditionedFit<'_, '_, '_>,
    window: (usize, usize),
    counts: (usize, usize),
    critical: usize,
    passes: bool,
) -> TestResult {
    let before: [[u64; 4]; 6] = fields(fit).map(|values| values.map(f64::to_bits));
    let runs: ConditionedResidualRuns<'_, '_, '_, '_> = fit.residual_runs()?;
    assert!(ptr::eq(runs.fit(), fit));
    assert_eq!((runs.decision_start(), runs.decision_count()), window);
    assert_eq!((runs.decision_runs(), runs.fitted_runs()), counts);
    assert_eq!(runs.critical_runs(), critical);
    assert_eq!(runs.passes(), passes);
    assert_eq!(format!("{runs:?}"), "ConditionedResidualRuns { .. }");
    assert_eq!(fields(fit).map(|values| values.map(f64::to_bits)), before);
    Ok(())
}

/// Perturb only the oldest numerator. Exact least squares gives three runs
/// throughout. With separate rounding, deltas 40 and 41 give `+--000+++`
/// and `+-------0`. Grouping the prediction before subtraction would turn
/// point six into zero at 109 and give four runs. At 108 both orders give three.
/// # Errors
/// Propagate fixture, fit and report failures.
/// # Panics
/// Require the frozen first phase, intercept, slope and SSE bits in normalized units.
#[test]
fn conditioned_runs_use_computed_signs() -> TestResult {
    let controls: [(i128, [u64; 4], usize, bool); 4] = [
        (
            40,
            [
                0xbfef_ffff_ffff_fffb,
                0xbca0_0000_0000_0000,
                0x3fef_ffff_ffff_fffe,
                0x3993_d000_0000_0000,
            ],
            6,
            true,
        ),
        (
            41,
            [
                0xbfef_ffff_ffff_fffa,
                0,
                0x3fef_ffff_ffff_fffe,
                0x399b_5000_0000_0000,
            ],
            3,
            false,
        ),
        (
            108,
            [
                0xbfef_ffff_ffff_fff2,
                0xbca0_0000_0000_0000,
                0x3fef_ffff_ffff_fffa,
                0x39be_5400_0000_0000,
            ],
            3,
            false,
        ),
        (
            109,
            [
                0xbfef_ffff_ffff_fff1,
                0xbcb4_0000_0000_0000,
                0x3fef_ffff_ffff_fff7,
                0x39c5_6680_0000_0000,
            ],
            3,
            false,
        ),
    ];
    for (delta, bits, expected, passes) in controls {
        let mut phases: [i128; 9] =
            [-8_i128, -7, -6, -5, -4, -3, -2, -1, 0].map(|v| v * (DENOMINATOR / 1024));
        phases[0] += delta;
        let input: Vec<ExactObservationRow> =
            seconds_rows(&[0, 1, 2, 3, 4, 5, 6, 7, 8], &phases, &[1.0; 9])?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 0)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        let actual: [f64; 4] = [
            suffix.point(0).ok_or("oldest point")?.normalized_phase(),
            fit.normalized_intercept().value(),
            fit.normalized_rate().value(),
            fit.normalized_weighted_sse().value(),
        ];
        assert_eq!(actual.map(f64::to_bits), bits, "delta {delta}");
        assert_runs(&fit, (0, 9), (expected, expected), 3, passes)?;
        assert_eq!(snapshot(&input), before);
    }
    Ok(())
}

/// K=49 puts the extra point exactly on the fitted line. K=50 joins the
/// next positive run. For H=26 and 27, discard just the first two points
/// for the decision. Including them or rebuilding the suffix divisors
/// (49/16 instead of 16) would give four runs in both cases.
/// # Errors
/// Propagate row, preparation, retained point, fit and report failures.
/// # Panics
/// Require the original chart, suffix-only SSE and strict threshold result.
#[test]
fn conditioned_runs_keep_parent_window() -> TestResult {
    let unit: i128 = DENOMINATOR / 1024;
    for (k, expected, passes) in [(49_i128, 4_usize, true), (50, 3, false)] {
        let phases: [i128; 9] = [k, 49, 36, 25, 16, 9, 4, 1, 0].map(|v| v * unit);
        let input: Vec<ExactObservationRow> =
            seconds_rows(&[0, 1, 2, 3, 4, 5, 6, 7, 8], &phases, &[1.0; 9])?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 1)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        assert_runs(&fit, (0, 9), (expected, 3), 3, passes)?;
        assert_eq!(fit.suffix().original_start(), 1);
        assert_eq!(
            fit.normalized_weighted_sse().value().to_bits(),
            0x3fa5_0000_0000_0000
        );
        assert_eq!(snapshot(&input), before);
    }
    for (h, expected, passes) in [(26_i128, 4_usize, true), (27, 3, false)] {
        let phases: [i128; 12] = [0, 0, h, 28, 28, 28, 28, 16, 9, 4, 1, 0].map(|v| v * unit);
        let input: Vec<ExactObservationRow> = seconds_rows(
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            &phases,
            &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0],
        )?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 7)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        assert_runs(&fit, (2, 10), (expected, 3), 3, passes)?;
        assert!(ptr::eq(fit.suffix(), &raw const suffix));
        assert!(ptr::eq(suffix.parent(), &raw const parent));
        assert_eq!(suffix.original_start(), 7);
        assert_eq!(suffix.sample_count(), 5);
        for (local, divisor) in [16.0_f64, 16.0, 16.0, 1.0, 1.0].into_iter().enumerate() {
            let point: &PreparedConditionedPoint<'_> = suffix.point(local).ok_or("fitted point")?;
            assert!(ptr::eq(
                point,
                parent.point(7 + local).ok_or("parent point")?
            ));
            assert!(ptr::eq(point.original_row(), &raw const input[7 + local]));
            assert_eq!(point.variance_divisor().to_bits(), divisor.to_bits());
        }
        assert_eq!(
            fit.normalized_weighted_sse().value().to_bits(),
            0x3f6d_1af2_86bc_a1b0
        );
        assert_eq!(snapshot(&input), before);
    }
    // The last six quadratic samples give +----+. Changing only earlier
    // rows spans both neighbors of the twelve-row threshold and equality.
    let seconds: Vec<u64> = (0..15).collect();
    let prefixes: [([i128; 6], usize, bool); 3] = [
        ([64; 6], 3, false),
        ([0; 6], 4, false),
        ([64, 0, 0, 0, 0, 0], 5, true),
    ];
    for (prefix, expected, passes) in prefixes {
        let mut phases: [i128; 15] = [0, 128, 0, 0, 0, 0, 0, 0, 0, 25, 16, 9, 4, 1, 0];
        phases[3..9].copy_from_slice(&prefix);
        let input: Vec<ExactObservationRow> =
            seconds_rows(&seconds, &phases.map(|v| v * unit), &[1.0; 15])?;
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 9)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        assert_runs(&fit, (3, 12), (expected, 3), 4, passes)?;
        assert_eq!(
            fit.normalized_weighted_sse().value().to_bits(),
            0x3f62_aaaa_aaaa_aaac
        );
    }
    Ok(())
}

/// Every zero starts a run in each window, across all 62 ready suffixes.
/// # Errors
/// Propagate unexpected failure of any checked row, suffix, fit or report.
/// # Panics
/// Require zero SSE and the critical value for the actual decision length.
#[test]
fn conditioned_runs_count_every_zero() -> TestResult {
    // Even lengths 6 through 64 from the independent table in private/runs_guards.rs.
    let critical: [usize; 30] = [
        0, 2, 3, 4, 5, 5, 6, 7, 8, 9, 9, 10, 11, 12, 13, 14, 14, 15, 16, 17, 18, 19, 20, 21, 21,
        22, 23, 24, 25, 26,
    ];
    let seconds: Vec<u64> = (0..64).collect();
    let input: Vec<ExactObservationRow> = seconds_rows(&seconds, &[0; 64], &[1.0; 64])?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
    for count in 3_usize..=64 {
        let suffix: ConditionedSuffix<'_, '_> = ready(&parent, 64 - count)?;
        let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(&suffix)?;
        let length: usize = (2 * count).min(64);
        assert_runs(
            &fit,
            (64 - length, length),
            (length, count),
            critical[length / 2 - 3],
            true,
        )?;
        assert_eq!(fit.normalized_weighted_sse().value().to_bits(), 0);
    }
    assert_eq!(snapshot(&input), before);
    Ok(())
}

/// Exercise the public search once and return its unmodified terminal output.
/// # Errors
/// Propagate selection failure or report a missing expected observation.
/// # Panics
/// Require the original owner, contiguous borrowed rows and points, exact
/// decision and fitted populations, explicit floor, stop reason and redaction.
fn checked_selection<'batch, 'rows>(
    parent: &'batch PreparedConditionedBatch<'rows>,
    input: &[ExactObservationRow],
    minimum: usize,
    start: usize,
    window: (usize, usize),
    runs: (usize, usize, usize),
    stop: ConditionedSelectionStop,
) -> TestResult<ConditionedSelection<'batch, 'rows>> {
    let selected: ConditionedSelection<'_, '_> = parent.select_suffix(minimum)?;
    assert_eq!(format!("{selected:?}"), "ConditionedSelection { .. }");
    assert_eq!(selected.minimum(), minimum);
    assert_eq!(selected.stop(), stop);
    assert_eq!(
        (selected.decision_start(), selected.decision_count()),
        window
    );
    assert_eq!(
        (
            selected.decision_runs(),
            selected.fitted_runs(),
            selected.critical_runs()
        ),
        runs
    );
    let suffix: &ConditionedSuffix<'_, '_> = selected.suffix();
    let retained: &[ExactObservationRow] = input.get(start..).ok_or("expected fitted range")?;
    assert!(ptr::eq(suffix.parent(), parent));
    assert!(ptr::eq(parent.original_rows(), input));
    assert_eq!(suffix.original_start(), start);
    assert_eq!(suffix.sample_count(), retained.len());
    assert_eq!(selected.degrees_of_freedom(), retained.len() - 2);
    for (local, row) in retained.iter().enumerate() {
        let point: &PreparedConditionedPoint<'_> = suffix.point(local).ok_or("selected point")?;
        assert!(ptr::eq(
            point,
            parent.point(start + local).ok_or("parent point")?
        ));
        assert!(ptr::eq(point.original_row(), row));
        assert!(ptr::eq(
            suffix.original_row(local).ok_or("selected row")?,
            row
        ));
    }
    for index in [retained.len(), usize::MAX] {
        assert!(suffix.point(index).is_none());
        assert!(suffix.original_row(index).is_none());
    }
    Ok(selected)
}

/// Observe all five lifted quantities without fitting a second line.
/// # Panics
/// Require the frozen operation order and containment of the exact targets.
fn assert_selected_statistics(
    selected: &ConditionedSelection<'_, '_>,
    [correction, frequency, weighted_sum, slope, intercept]: [ScalarFact; 5],
) {
    assert_scalar(phase(selected.phase_correction_seconds()), correction);
    assert_scalar(rate(selected.frequency_ratio()), frequency);
    assert_scalar(sse(selected.weighted_seconds_squared()), weighted_sum);
    assert_error_bounds(
        selected.rate_standard_error(),
        selected.phase_standard_error(),
        [slope, intercept],
    );
}

/// In units of 1/1024 second, the five-row weighted projection gives
/// a = -17/19, b = -58/19, SSE = 553/152. The centered sum is 95/56.
/// Its separate rounded contributions sum to 0x3ffb24924924924a, one
/// bit above the once-rounded value. This changes the rate error.
const WEIGHTED_FIVE: [ScalarFact; 5] = [
    fact(
        0xbf4c_a1af_286b_ca16,
        0xbf4c_a1af_286b_ca1b,
        0xbf4c_a1af_286b_ca1a,
        0x3c23_ca1a_f286_bca2,
    ),
    fact(
        0xbf68_6bca_1af2_86bb,
        0xbf68_6bca_1af2_86bd,
        0xbf68_6bca_1af2_86bc,
        0x3c2a_1af2_86bc_a1b0,
    ),
    fact(
        0x3ecd_1af2_86bc_a1b0,
        0x3ecd_1af2_86bc_a1af,
        0x3ecd_1af2_86bc_a1b0,
        0x3b7a_f286_bca1_af29,
    ),
    fact(
        0x3f4b_0e50_e289_ce90,
        0x3f4b_0e50_e289_ce90,
        0x3f4b_0e50_e289_ce91,
        0x3bf9_d0ec_ddc5_cbd3,
    ),
    fact(
        0x3f4e_adb4_3ead_e0b6,
        0x3f4e_adb4_3ead_e0b6,
        0x3f4e_adb4_3ead_e0b7,
        0x3b86_3bb6_3f51_dc05,
    ),
];

/// One further removal leaves weights (1,1,16,16)/16. The determinant
/// is 545/256, yielding (a,b,SSE) = (-46,-225,136)/109 in the same units.
/// Squared coefficient errors are (68/109) * (34,29) * 16/545.
const WEIGHTED_FOUR: [ScalarFact; 5] = [
    fact(
        0xbf3b_0259_3f69_b026,
        0xbf3b_0259_3f69_b026,
        0xbf3b_0259_3f69_b025,
        0x3bdb_0259_3f69_b026,
    ),
    fact(
        0xbf60_8385_df1e_8838,
        0xbf60_8385_df1e_8839,
        0xbf60_8385_df1e_8838,
        0x3c07_7c7a_20e1_77c8,
    ),
    fact(
        0x3eb3_f69b_0259_3f68,
        0x3eb3_f69b_0259_3f69,
        0x3eb3_f69b_0259_3f6a,
        0x3b7b_0259_3f69_b026,
    ),
    fact(
        0x3f49_4076_2161_3c9e,
        0x3f49_4076_2161_3c9f,
        0x3f49_4076_2161_3ca0,
        0x3c07_4285_3862_5cdf,
    ),
    fact(
        0x3f47_523d_cb00_c8be,
        0x3f47_523d_cb00_c8bf,
        0x3f47_523d_cb00_c8c0,
        0x3c06_d12e_ee95_cf0d,
    ),
];

/// Starts 0 through 6 give at most four runs against four. At start 7
/// the decision window excludes rows 0 and 1. Changing only row 2 turns
/// 4 > 3 into 3 = 3, with three fitted runs and identical statistics.
/// Start 8 passes 3 > 2 when the floor permits another removal.
/// # Errors
/// Propagate row, preparation, selection and observation failures.
/// # Panics
/// Require strict first pass, original divisors, exact statistics and intact rows.
#[test]
fn conditioned_selection_stops_at_first_pass() -> TestResult {
    use ConditionedSelectionStop::{MinimumFallback, RunsPassed};
    for h in [26_i128, 27] {
        let phases: [i128; 12] =
            [0, 0, h, 64, 49, 36, 25, 16, 9, 4, 1, 0].map(|v| v * (DENOMINATOR / 1024));
        let input: Vec<ExactObservationRow> = seconds_rows(
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            &phases,
            &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0],
        )?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        for minimum in [3_usize, 5] {
            let (start, window, runs, stop): (
                usize,
                (usize, usize),
                (usize, usize, usize),
                ConditionedSelectionStop,
            ) = match (h, minimum) {
                (27, 3) => (8, (4, 8), (3, 3, 2), RunsPassed),
                (27, 5) => (7, (2, 10), (3, 3, 3), MinimumFallback),
                (26, 3 | 5) => (7, (2, 10), (4, 3, 3), RunsPassed),
                _ => return Err("unexpected weighted fixture".into()),
            };
            let selected: ConditionedSelection<'_, '_> =
                checked_selection(&parent, &input, minimum, start, window, runs, stop)?;
            for index in start..12 {
                let point: &PreparedConditionedPoint<'_> = selected
                    .suffix()
                    .point(index - start)
                    .ok_or("weighted point")?;
                let expected: f64 = if index < 10 { 16.0 } else { 1.0 };
                assert_eq!(point.variance_divisor().to_bits(), expected.to_bits());
            }
            assert_selected_statistics(
                &selected,
                if start == 7 {
                    WEIGHTED_FIVE
                } else {
                    WEIGHTED_FOUR
                },
            );
            assert_eq!(snapshot(&input), before);
        }
    }
    Ok(())
}

/// Represent a dyadic target whose independently rounded point is exact.
const fn exact_fact(bits: u64) -> ScalarFact {
    fact(bits, bits, bits, 0)
}

/// A unit-spaced quadratic on k rows has a = -(k-1)(k-2)/6, b = 1-k
/// and SSE = k(k²-1)(k²-4)/180 in phase units of 1/1024 second.
/// For k = 7 the centered time sum is 28 and five degrees remain.
const QUADRATIC_SEVEN: [ScalarFact; 5] = [
    exact_fact(0xbf74_0000_0000_0000),
    exact_fact(0xbf78_0000_0000_0000),
    exact_fact(0x3f15_0000_0000_0000),
    fact(
        0x3f48_c97e_f43f_7248,
        0x3f48_c97e_f43f_7247,
        0x3f48_c97e_f43f_7248,
        0x3bdf_686f_fcf9_6727,
    ),
    fact(
        0x3f66_57c0_b262_5eb5,
        0x3f66_57c0_b262_5eb4,
        0x3f66_57c0_b262_5eb5,
        0x3c18_f0bc_ebcf_9062,
    ),
];

/// The preceding quadratic suffix has centered time sum 42, six degrees
/// of freedom and twice the seven-row SSE.
const QUADRATIC_EIGHT: [ScalarFact; 5] = [
    exact_fact(0xbf7c_0000_0000_0000),
    exact_fact(0xbf7c_0000_0000_0000),
    exact_fact(0x3f25_0000_0000_0000),
    fact(
        0x3f4a_20bd_700c_2c3e,
        0x3f4a_20bd_700c_2c3d,
        0x3f4a_20bd_700c_2c3e,
        0x3b9f_de99_f289_43c8,
    ),
    fact(
        0x3f6b_5340_70e9_620c,
        0x3f6b_5340_70e9_620c,
        0x3f6b_5340_70e9_620d,
        0x3c03_b2cd_2aae_3021,
    ),
];

/// Read lifted point bits in the same order as the five scalar facts.
fn selected_points(selected: &ConditionedSelection<'_, '_>) -> [u64; 5] {
    [
        selected.phase_correction_seconds().value(),
        selected.frequency_ratio().value(),
        selected.weighted_seconds_squared().value(),
        selected.rate_standard_error().value(),
        selected.phase_standard_error().value(),
    ]
    .map(f64::to_bits)
}

/// On the quadratic, starts 0 through 4 give three runs against four.
/// Start 5 has two computed zeros and five runs. A floor of seven
/// must therefore return the same pass as three. Eight stops earlier.
/// For the nine-row perturbations, lift the C25 points by 2^-7, 2^-10
/// and 2^-14. Use seven degrees, mean -4 and centered time sum 60.
/// # Errors
/// Propagate unexpected construction or terminal estimation failures.
/// # Panics
/// Require pass precedence at the floor and the computed residual signs.
#[test]
fn conditioned_selection_distinguishes_minimum() -> TestResult {
    use ConditionedSelectionStop::{MinimumFallback, RunsPassed};
    let phases: [i128; 12] =
        [121, 100, 81, 64, 49, 36, 25, 16, 9, 4, 1, 0].map(|v| v * (DENOMINATOR / 1024));
    let input: Vec<ExactObservationRow> =
        seconds_rows(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], &phases, &[1.0; 12])?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
    for (minimum, start, count, stop, facts) in [
        (3, 5, 5, RunsPassed, QUADRATIC_SEVEN),
        (7, 5, 5, RunsPassed, QUADRATIC_SEVEN),
        (8, 4, 3, MinimumFallback, QUADRATIC_EIGHT),
    ] {
        let selected: ConditionedSelection<'_, '_> = checked_selection(
            &parent,
            &input,
            minimum,
            start,
            (0, 12),
            (count, count, 4),
            stop,
        )?;
        assert_selected_statistics(&selected, facts);
        assert_eq!(snapshot(&input), before);
    }

    for (delta, count, stop, points) in [
        (
            40_i128,
            6,
            RunsPassed,
            [
                0xbc30_0000_0000_0000,
                0x3f4f_ffff_ffff_fffe,
                0x38b3_d000_0000_0000,
                0x3c0b_ccf7_7517_fae5,
                0x3c30_8b71_3bc5_db66,
            ],
        ),
        (
            41,
            3,
            MinimumFallback,
            [
                0,
                0x3f4f_ffff_ffff_fffe,
                0x38bb_5000_0000_0000,
                0x3c10_5212_ae89_7c7e,
                0x3c33_6ce6_ca12_c390,
            ],
        ),
    ] {
        let mut phases: [i128; 9] =
            [-8, -7, -6, -5, -4, -3, -2, -1, 0].map(|v| v * (DENOMINATOR / 1024));
        phases[0] += delta;
        let input: Vec<ExactObservationRow> =
            seconds_rows(&[0, 1, 2, 3, 4, 5, 6, 7, 8], &phases, &[1.0; 9])?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let parent: PreparedConditionedBatch<'_> = prepared(&input, 0.25)?;
        let selected: ConditionedSelection<'_, '_> =
            checked_selection(&parent, &input, 9, 0, (0, 9), (count, count, 3), stop)?;
        assert_eq!(selected_points(&selected), points);
        assert_eq!(snapshot(&input), before);
    }
    Ok(())
}

/// Check the public candidate position and typed source on the same refusal.
/// # Panics
/// Reject a skipped candidate, flattened error, changed cause or partial result.
fn assert_candidate_failure(
    parent: &PreparedConditionedBatch<'_>,
    minimum: usize,
    start: usize,
    source: ConditionedFitError,
) {
    let error: Option<ConditionedSelectionError> = parent.select_suffix(minimum).err();
    assert_eq!(
        error,
        Some(ConditionedSelectionError::Candidate { start, source })
    );
    assert_eq!(
        error.map(|cause| cause.to_string()),
        Some(format!("conditioned suffix {start} failed"))
    );
    assert_eq!(
        error
            .as_ref()
            .and_then(Error::source)
            .and_then(|cause| cause.downcast_ref::<ConditionedFitError>()),
        Some(&source)
    );
}

/// The five-row zero-sum pulse used by the scale-preservation controls has
/// signs 0+-+0, so it passes immediately even with room for further pruning.
/// At one-second spacing m=11 loses the rate. At quarter-second spacing
/// m=6 first loses the phase base. Check each adjacent success separately.
/// # Errors
/// Propagate fixture, admission and legal-neighbor failures.
/// # Panics
/// Require minimum admission before arithmetic, both original causes,
/// unchanged observations and the lifted points at m=12 and m=7.
#[test]
fn conditioned_selection_preserves_failure() -> TestResult {
    use ConditionedFitStage::{PhaseStandardError, RateStandardError};
    for (step, failing, stage, healthy) in [
        (
            1_000_000_000_u64,
            11_i128,
            RateStandardError,
            [0, 0, 14, 0x1e60_0000_0000_0000, 0x1e73_988e_1409_212e],
        ),
        (
            250_000_000,
            6,
            PhaseStandardError,
            [0, 0, 5, 0x1e70_0000_0000_0000, 0x1e66_a09e_667f_3bcd],
        ),
    ] {
        for m in [failing, failing + 1] {
            let c: i128 = m * (DENOMINATOR >> 28);
            let refs: [(u64, bool); 5] = [0, 1, 2, 3, 4].map(|i| (i * step, false));
            let input: Vec<ExactObservationRow> = rows(
                &refs,
                &[0, c, -2 * c, c, 0],
                &[1.0, LARGE_DISTANCE, LARGE_DISTANCE, LARGE_DISTANCE, 1.0],
            )?;
            let before: Vec<RowSnapshot> = snapshot(&input);
            let parent: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
            for minimum in [0, 1, 2, 6, usize::MAX] {
                let error: Option<ConditionedSelectionError> = parent.select_suffix(minimum).err();
                assert_eq!(error, Some(ConditionedSelectionError::InvalidMinimum));
                assert!(error.as_ref().and_then(Error::source).is_none());
                assert_eq!(snapshot(parent.original_rows()), before);
            }
            for minimum in [3, 5] {
                if m == failing {
                    assert_candidate_failure(
                        &parent,
                        minimum,
                        0,
                        ConditionedFitError::Arithmetic {
                            stage,
                            index: None,
                            operation: ConditionedFitOperation::Divide,
                            issue: ConditionedFitIssue::PointUnderflow,
                        },
                    );
                } else {
                    let selected: ConditionedSelection<'_, '_> = checked_selection(
                        &parent,
                        &input,
                        minimum,
                        0,
                        (0, 5),
                        (5, 5, 0),
                        ConditionedSelectionStop::RunsPassed,
                    )?;
                    assert_eq!(selected_points(&selected), healthy);
                }
                assert_eq!(snapshot(&input), before);
            }
        }
    }
    check_second_candidate_failure()
}

/// Give row 5 weight 2^-1024 and place it 1 ns past the mean of the
/// seven unit-weight rows left at start 1. At start 0 the normalized
/// mean is -89/256 and the signs are ++------+. At start 1 the mean
/// becomes -10/32. The weighted delta survives at about 1.74e-319,
/// but multiplying by the delta again rounds to zero.
/// # Errors
/// Propagate real construction, original-point and full-fit failures.
/// # Panics
/// Require failure at the second candidate with the original row index.
/// The earlier complete result must stay readable after the refusal.
fn check_second_candidate_failure() -> TestResult {
    let mut refs: [(u64, bool); 9] =
        [0_u64, 2, 4, 6, 8, 9, 10, 14, 19].map(|t| (t * 1_000_000_000, false));
    refs[5].0 += 1;
    let phases: [i128; 9] =
        [361, 289, 225, 169, 121, 100, 81, 25, 0].map(|v| v * (DENOMINATOR / 1024));
    let input: Vec<ExactObservationRow> = rows(
        &refs,
        &phases,
        &[1.0, 1.0, 1.0, 1.0, 1.0, LARGE_DISTANCE, 1.0, 1.0, 1.0],
    )?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let parent: PreparedConditionedBatch<'_> = prepared(&input, 1.0)?;
    assert_eq!(parent.time_scale_exponent(), 5);
    let tiny: &PreparedConditionedPoint<'_> = parent.point(5).ok_or("tiny weight")?;
    assert_eq!(tiny.variance_divisor().to_bits(), LARGE_DIVISOR_BITS);
    let prior: ConditionedSelection<'_, '_> = checked_selection(
        &parent,
        &input,
        9,
        0,
        (0, 9),
        (3, 3, 3),
        ConditionedSelectionStop::MinimumFallback,
    )?;
    let points: [u64; 5] = [
        0xbfab_4a2b_10bf_66e0,
        0xbf93_2fd9_b839_6baa,
        0x3f82_9a17_ecdc_1cb5,
        0x3f61_9b86_eec2_53fd,
        0x3f9b_bded_0ab4_ac93,
    ];
    assert_eq!(selected_points(&prior), points);
    for minimum in [3, 8] {
        assert_candidate_failure(
            &parent,
            minimum,
            1,
            ConditionedFitError::Arithmetic {
                stage: ConditionedFitStage::Geometry,
                index: Some(5),
                operation: ConditionedFitOperation::Multiply,
                issue: ConditionedFitIssue::PointUnderflow,
            },
        );
        assert_eq!(selected_points(&prior), points);
        assert!(ptr::eq(prior.suffix().point(5).ok_or("prior point")?, tiny));
        assert_eq!(snapshot(&input), before);
    }
    Ok(())
}

/// Admit a ready history and check both original slices before selection.
/// # Errors
/// Propagate admission or reject an unexpectedly short fixture.
/// # Panics
/// Require the original rows and current-relative points without prefix weights.
fn history_batch(
    input: &[ExactObservationRow],
    prefix: usize,
    precision: f64,
) -> TestResult<PreparedConditionedBatch<'_>> {
    let outcome: ConditionedBatchOutcome<'_> =
        prepare_conditioned_history(context(), input, prefix, precision)?;
    let ConditionedBatchOutcome::Prepared(batch) = outcome else {
        return Err("expected ready history".into());
    };
    let current: &[ExactObservationRow] = input.get(prefix..).ok_or("current rows")?;
    assert_eq!(batch.retained_prefix(), prefix);
    assert!(ptr::eq(batch.decision_rows(), input));
    assert!(ptr::eq(batch.original_rows(), current));
    assert!(ptr::eq(batch.newest_row(), current.last().ok_or("anchor")?));
    assert_eq!(batch.sample_count(), current.len());
    for (index, row) in current.iter().enumerate() {
        let point: &PreparedConditionedPoint<'_> = batch.point(index).ok_or("current point")?;
        assert!(ptr::eq(point.original_row(), row));
    }
    assert!(batch.point(current.len()).is_none());
    Ok(batch)
}

/// Check the configured floor against the actual selection and direct fit.
/// # Errors
/// Propagate any unexpected refusal or missing fitted row.
/// # Panics
/// Require combined decision indices, current-relative point access, and
/// all five terminal statistics from the same original fitted suffix.
fn history_selection<'batch, 'rows>(
    batch: &'batch PreparedConditionedBatch<'rows>,
    configured: usize,
    minimum: usize,
    start: usize,
    window: (usize, usize),
    runs: (usize, usize, usize),
    stop: ConditionedSelectionStop,
) -> TestResult<ConditionedSelection<'batch, 'rows>> {
    let selected: ConditionedSelection<'_, '_> = batch.select_history_suffix(configured)?;
    assert_eq!(selected.minimum(), minimum);
    assert_eq!(selected.start(), start);
    assert_eq!(selected.stop(), stop);
    assert_eq!(selected.decision_start(), window.0);
    assert_eq!(selected.decision_count(), window.1);
    assert_eq!(selected.decision_runs(), runs.0);
    assert_eq!(selected.fitted_runs(), runs.1);
    assert_eq!(selected.critical_runs(), runs.2);
    let suffix: &ConditionedSuffix<'_, '_> = selected.suffix();
    let retained: &[ExactObservationRow] =
        batch.decision_rows().get(start..).ok_or("fitted rows")?;
    assert!(ptr::eq(suffix.parent(), batch));
    assert_eq!(suffix.original_start(), start - batch.retained_prefix());
    assert_eq!(suffix.sample_count(), retained.len());
    assert_eq!(selected.degrees_of_freedom(), retained.len() - 2);
    for (index, row) in retained.iter().enumerate() {
        assert!(ptr::eq(
            suffix.original_row(index).ok_or("fitted row")?,
            row
        ));
    }
    let fit: ConditionedFit<'_, '_, '_> = fit_conditioned_suffix(suffix)?;
    assert_runs(
        &fit,
        window,
        (runs.0, runs.1),
        runs.2,
        stop == ConditionedSelectionStop::RunsPassed,
    )?;
    let scale: ConditionedResidualScale<'_, '_, '_, '_> = fit.residual_scale()?;
    let errors: ConditionedStandardErrors<'_, '_, '_, '_, '_> = scale.standard_errors()?;
    assert_eq!(
        selected_points(&selected),
        [
            fit.phase_correction_seconds().value(),
            fit.frequency_ratio().value(),
            fit.weighted_seconds_squared().value(),
            errors.rate().value(),
            errors.phase().value(),
        ]
        .map(f64::to_bits)
    );
    Ok(selected)
}

/// S145 drops time zero in round one. With time 12 appended, keeping
/// that row for runs alone gives five runs and preserves all twelve
/// current points. Its phase on their chart is 7.5. Including its lower
/// distance in the weights would instead give rate 27/17392.
/// # Errors
/// Propagate checked row, chart, selection and direct fit failures.
/// # Panics
/// Require both distance choices to preserve the current fit and input.
#[test]
fn conditioned_history_retains_decision_rows() -> TestResult {
    use ConditionedSelectionStop::RunsPassed;
    let precision: f64 = 1.0 / 1024.0;
    let phases: [i128; 13] = [512, -21, 27, 27, 27, -27, -27, -27, -27, 16, 16, 16, 32]
        .map(|value| value * (DENOMINATOR / 512));
    let times: Vec<u64> = (0..13).collect();
    let mut distances: [f64; 13] = [4.0 * precision; 13];
    distances[12] = 5.0 * precision;
    let input: Vec<ExactObservationRow> = seconds_rows(&times, &phases, &distances)?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let first: PreparedConditionedBatch<'_> = history_batch(&input[..12], 0, precision)?;
    let prior: ConditionedSelection<'_, '_> =
        history_selection(&first, 3, 3, 1, (0, 12), (5, 4, 4), RunsPassed)?;
    assert_eq!(prior.suffix().sample_count(), 11);
    let deleted: PreparedConditionedBatch<'_> = prepared(&input[1..], precision)?;
    let shortened: ConditionedSelection<'_, '_> = deleted.select_suffix(3)?;
    assert_eq!(
        (shortened.start(), shortened.suffix().sample_count()),
        (4, 8)
    );
    let baseline: [u64; 5] = retained_points(&input, precision)?;
    assert_eq!(snapshot(&input), before);

    distances[0] = precision;
    let low: Vec<ExactObservationRow> = seconds_rows(&times, &phases, &distances)?;
    let before: Vec<RowSnapshot> = snapshot(&low);
    assert_eq!(retained_points(&low, precision)?, baseline);
    assert_eq!(snapshot(&low), before);
    Ok(())
}

/// Read all five S145 point values after checking the exact second-round fit.
/// # Errors
/// Propagate any unexpectedly missing row, chart or estimate.
/// # Panics
/// Require the current chart and bounds to enclose the independent rationals.
fn retained_points(input: &[ExactObservationRow], precision: f64) -> TestResult<[u64; 5]> {
    use ConditionedSelectionStop::RunsPassed;
    let batch: PreparedConditionedBatch<'_> = history_batch(input, 1, precision)?;
    assert_eq!(
        (batch.time_scale_exponent(), batch.phase_scale_exponent()),
        (4, -3)
    );
    assert_eq!(
        batch.newest_row().corrected_phase_numerator(),
        DENOMINATOR / 16
    );
    for index in 0..12 {
        let point: &PreparedConditionedPoint<'_> = batch.point(index).ok_or("S145 point")?;
        assert_eq!(point.variance_divisor().to_bits(), 1.0_f64.to_bits());
    }
    let selected: ConditionedSelection<'_, '_> =
        history_selection(&batch, 3, 3, 1, (0, 13), (5, 4, 4), RunsPassed)?;
    // At each magnitude, exact division leaves 22/39, 9/13 and
    // 32/39 of one ulp. Each magnitude rounds up. The correction
    // plus the exact newest anchor gives phase 23/1248 seconds.
    let correction: f64 = -55.0 / 1248.0;
    let frequency: f64 = 1.0 / 416.0;
    let weighted_sum: f64 = 34_291.0 / 1_277_952.0;
    assert!(selected.phase_correction_seconds().lower() <= correction);
    assert!(selected.phase_correction_seconds().upper() >= correction.next_up());
    assert!(selected.frequency_ratio().lower() > 27.0 / 17_392.0);
    assert!(selected.frequency_ratio().lower() <= frequency.next_down());
    assert!(selected.frequency_ratio().upper() >= frequency);
    assert!(selected.weighted_seconds_squared().lower() <= weighted_sum.next_down());
    assert!(selected.weighted_seconds_squared().upper() >= weighted_sum);
    Ok(selected_points(&selected))
}

/// For k=8,7,6 all twelve decisions tie the four-run threshold. At k=5
/// the final ten start at h. The exact line -2-4x predicts 34 there, so
/// h=33 passes and h=35 ties. At k=4 the earlier rows leave the window.
/// # Errors
/// Preserve fixture, selection and residual calculation failures.
/// # Panics
/// Require the strict cutoff, floor precedence and exact dyadic lines.
#[test]
fn conditioned_history_truncates_decision_window() -> TestResult {
    use ConditionedSelectionStop::{MinimumFallback, RunsPassed};
    for h in [33_i128, 35] {
        let phases: [i128; 12] =
            [0, 0, h, 49, 42, 43, 25, 16, 9, 4, 1, 0].map(|value| value * (DENOMINATOR / 1024));
        let input: Vec<ExactObservationRow> =
            seconds_rows(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], &phases, &[1.0; 12])?;
        let before: Vec<RowSnapshot> = snapshot(&input);
        let batch: PreparedConditionedBatch<'_> = history_batch(&input, 4, 0.25)?;
        assert_eq!(
            batch.select_suffix(9).err(),
            Some(ConditionedSelectionError::InvalidMinimum)
        );
        for minimum in [0, 2, 65, usize::MAX] {
            assert_eq!(
                batch.select_history_suffix(minimum).err(),
                Some(ConditionedSelectionError::InvalidMinimum)
            );
        }
        for (configured, minimum, start) in [(64, 8, 4), (7, 7, 5), (6, 6, 6)] {
            let tied: ConditionedSelection<'_, '_> = history_selection(
                &batch,
                configured,
                minimum,
                start,
                (0, 12),
                (4, 3, 4),
                MinimumFallback,
            )?;
            assert_eq!(tied.suffix().sample_count(), minimum);
        }
        for minimum in [5_usize, 3] {
            let (start, window, runs, stop): (
                usize,
                (usize, usize),
                (usize, usize, usize),
                ConditionedSelectionStop,
            ) = match (h, minimum) {
                (33, 3 | 5) => (7, (2, 10), (4, 3, 3), RunsPassed),
                (35, 5) => (7, (2, 10), (3, 3, 3), MinimumFallback),
                (35, 3) => (8, (4, 8), (3, 3, 2), RunsPassed),
                _ => return Err("unexpected history fixture".into()),
            };
            let selected: ConditionedSelection<'_, '_> =
                history_selection(&batch, minimum, minimum, start, window, runs, stop)?;
            let (correction, frequency, weighted_sum): (f64, f64, f64) = if start == 7 {
                (-2.0, -4.0, 14.0)
            } else {
                (-1.0, -3.0, 4.0)
            };
            assert_scalar(
                phase(selected.phase_correction_seconds()),
                exact_fact((correction / 1024.0).to_bits()),
            );
            assert_scalar(
                rate(selected.frequency_ratio()),
                exact_fact((frequency / 1024.0).to_bits()),
            );
            assert_scalar(
                sse(selected.weighted_seconds_squared()),
                exact_fact((weighted_sum / 1_048_576.0).to_bits()),
            );
            assert_eq!(snapshot(&input), before);
        }
    }
    Ok(())
}

/// Require a specific refusal before any history can be exposed.
/// # Panics
/// Reject a changed error family, combined index or original input bit.
fn assert_history_refused(
    input: &[ExactObservationRow],
    prefix: usize,
    expected: ConditionedWindowError,
) {
    let before: Vec<RowSnapshot> = snapshot(input);
    assert_eq!(
        prepare_conditioned_history(context(), input, prefix, 0.25).err(),
        Some(expected)
    );
    assert_eq!(snapshot(input), before);
}

/// Cross a valid three-row population with one retained observation.
/// Half a nanosecond before time one remains distinct in the input but
/// rounds to the same delta from the newest time, 2^33 seconds.
/// # Errors
/// Propagate fixture construction and valid-neighbor failures.
/// # Panics
/// Require typed refusals, intact caller data, and a usable retry.
#[test]
fn conditioned_history_rejects_crossed_inputs() -> TestResult {
    use ConditionedSelectionStop::RunsPassed;
    use ConditionedWindowError::{
        ContextMismatch, CountOutOfRange, DuplicateObservationKey, InvalidRetainedPrefix,
        NonIncreasingReference, RoundedReferenceCollision,
    };
    let input: Vec<ExactObservationRow> =
        seconds_rows(&[0, 1, 1 << 32, 1 << 33], &[0; 4], &[1.0; 4])?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let wrong: DeclaredObservationContext = DeclaredObservationContext::new(
        context().logical_source(),
        context().configuration_generation(),
        context().association_generation(),
        context().clock_generation(),
        NonZeroU64::MAX,
        context().path_generation(),
    );
    let key: NonZeroU64 = input[0].observation_key();
    let repeated: NonZeroU64 = input[1].observation_key();
    let exact: ConditionedWindowError = NonIncreasingReference { index: 1 };
    let rounded: ConditionedWindowError = RoundedReferenceCollision { index: 1 };
    for (owner, earlier_key, whole, half, expected) in [
        (wrong, key, 0, false, ContextMismatch { index: 0 }),
        (
            context(),
            repeated,
            0,
            false,
            DuplicateObservationKey { index: 1 },
        ),
        (context(), key, 1_000_000_000, false, exact),
        (context(), key, 1_000_000_000, true, exact),
        (context(), key, 999_999_999, true, rounded),
    ] {
        let earlier: ExactObservationRow =
            ExactObservationRow::new(owner, earlier_key, whole, half, 0, 1.0)?;
        assert_history_refused(&[earlier, input[1], input[2], input[3]], 1, expected);
    }
    for count in 0..=2 {
        let short: &[ExactObservationRow] = &input[..count];
        let outcome: ConditionedBatchOutcome<'_> =
            prepare_conditioned_history(context(), short, 0, 0.25)?;
        let ConditionedBatchOutcome::Insufficient(warmup) = outcome else {
            return Err("unexpected fit during warmup".into());
        };
        assert!(ptr::eq(warmup.original_rows(), short));
    }
    assert_history_refused(&input[..3], 1, InvalidRetainedPrefix);
    assert_history_refused(&input, usize::MAX, InvalidRetainedPrefix);
    let valid: PreparedConditionedBatch<'_> = history_batch(&input, 1, 0.25)?;
    let retry: ConditionedSelection<'_, '_> = valid.select_history_suffix(3)?;
    assert_eq!(
        (retry.start(), retry.decision_runs(), retry.fitted_runs()),
        (1, 4, 3)
    );
    assert_eq!(snapshot(&input), before);

    let times: Vec<u64> = (0..65).collect();
    let maximum: Vec<ExactObservationRow> = seconds_rows(&times, &[0; 65], &[1.0; 65])?;
    assert_history_refused(&maximum, 32, CountOutOfRange { count: 65 });
    assert_history_refused(&maximum[..64], 33, InvalidRetainedPrefix);
    let balanced: PreparedConditionedBatch<'_> = history_batch(&maximum[..64], 32, 0.25)?;
    let accepted: ConditionedSelection<'_, '_> =
        history_selection(&balanced, 64, 32, 32, (0, 64), (64, 32, 26), RunsPassed)?;
    assert_eq!(accepted.suffix().sample_count(), 32);
    check_translated_candidate_failure()
}

/// Translate the earlier second-candidate witness by one second and
/// prepend a decision-only row at time zero. The same tiny contribution
/// now fails at combined index six in the suffix starting at two.
/// # Errors
/// Propagate fixture, prior selection and retry failures.
/// # Panics
/// Require the original arithmetic cause and unchanged prior result and rows.
fn check_translated_candidate_failure() -> TestResult {
    use ConditionedSelectionStop::MinimumFallback;
    let mut refs: [(u64, bool); 10] =
        [0_u64, 1, 3, 5, 7, 9, 10, 11, 15, 20].map(|t| (t * 1_000_000_000, false));
    refs[6].0 += 1;
    let phases: [i128; 10] =
        [400, 361, 289, 225, 169, 121, 100, 81, 25, 0].map(|v| v * (DENOMINATOR / 1024));
    let input: Vec<ExactObservationRow> = rows(
        &refs,
        &phases,
        &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, LARGE_DISTANCE, 1.0, 1.0, 1.0],
    )?;
    let before: Vec<RowSnapshot> = snapshot(&input);
    let batch: PreparedConditionedBatch<'_> = history_batch(&input, 1, 1.0)?;
    let prior: ConditionedSelection<'_, '_> =
        history_selection(&batch, 9, 9, 1, (0, 10), (3, 3, 3), MinimumFallback)?;
    let points: [u64; 5] = selected_points(&prior);
    let source: ConditionedFitError = ConditionedFitError::Arithmetic {
        stage: ConditionedFitStage::Geometry,
        index: Some(6),
        operation: ConditionedFitOperation::Multiply,
        issue: ConditionedFitIssue::PointUnderflow,
    };
    assert_eq!(
        batch.select_history_suffix(8).err(),
        Some(ConditionedSelectionError::Candidate { start: 2, source })
    );
    assert_candidate_failure(&batch, 8, 2, source);
    assert_eq!(selected_points(&prior), points);
    assert_eq!(snapshot(&input), before);
    assert_eq!(selected_points(&batch.select_history_suffix(9)?), points);
    Ok(())
}

/// Check both public views of a nonempty history with no auxiliary rows.
/// # Errors
/// Reject missing anchors before attempting to inspect them.
/// # Panics
/// Require every committed field, including the current precision and exact newest row.
fn assert_unpruned_history(
    history: &time_core::ConditionedHistory,
    expected: &[ExactObservationRow],
    precision: f64,
) -> TestResult {
    assert_eq!(history.context(), context());
    assert_eq!(history.configured_minimum(), 64);
    assert_eq!(history.retained_prefix(), 0);
    assert_eq!(history.sample_count(), expected.len());
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(precision.to_bits())
    );
    assert_eq!(snapshot(history.decision_rows()), snapshot(expected));
    assert!(ptr::eq(history.original_rows(), history.decision_rows()));
    assert!(ptr::eq(
        history.newest_row().ok_or("missing newest row")?,
        history.original_rows().last().ok_or("empty current rows")?
    ));
    assert_eq!(history.report().is_some(), expected.len() >= 3);
    Ok(())
}

/// Fill exactly 64 slots through the exclusive append operation at a fixed floor.
/// # Errors
/// Propagate any early refusal or missing anchor.
/// # Panics
/// Require the original order and complete population after every commit.
fn fill_conditioned_history(
    input: &[ExactObservationRow],
    precision: f64,
) -> TestResult<time_core::ConditionedHistory> {
    assert_eq!(input.len(), 64);
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 64)?;
    for (index, row) in input.iter().enumerate() {
        history.prepare_append(*row, precision)?.commit();
        assert_unpruned_history(&history, &input[..=index], precision)?;
    }
    Ok(history)
}

/// Inspect all decision fields and preserve the five complete scalar enclosures by value.
/// # Errors
/// Refuse any missing report, anchor or unexpected empty observation view.
/// # Panics
/// Require the independently expected 64-row decision, counts, stop and originals.
fn full_history_bits(
    history: &time_core::ConditionedHistory,
    expected: &[ExactObservationRow],
    precision: f64,
    runs: usize,
    stop: ConditionedSelectionStop,
) -> TestResult<[[u64; 4]; 5]> {
    assert_eq!(expected.len(), 64);
    assert_unpruned_history(history, expected, precision)?;
    let report: &time_core::ConditionedHistoryReport = history.report().ok_or("full report")?;
    assert_eq!(report.start(), 0);
    assert_eq!(report.minimum(), 64);
    assert_eq!(report.stop(), stop);
    assert_eq!(report.decision_start(), 0);
    assert_eq!(report.decision_count(), 64);
    assert_eq!(report.decision_runs(), runs);
    assert_eq!(report.fitted_runs(), runs);
    assert_eq!(report.critical_runs(), 26);
    assert_eq!(report.degrees_of_freedom(), 62);
    Ok(report_enclosures(report))
}

/// Capture the point, endpoints and radius of each committed scalar without refitting.
fn report_enclosures(report: &time_core::ConditionedHistoryReport) -> [[u64; 4]; 5] {
    let slope: ConditionedRateStandardError = report.rate_standard_error();
    let intercept: ConditionedPhaseStandardError = report.phase_standard_error();
    [
        phase(report.phase_correction_seconds()),
        rate(report.frequency_ratio()),
        sse(report.weighted_seconds_squared()),
        [
            slope.value(),
            slope.lower(),
            slope.upper(),
            slope.absolute_error(),
        ],
        [
            intercept.value(),
            intercept.lower(),
            intercept.upper(),
            intercept.absolute_error(),
        ],
    ]
    .map(|fields: [f64; 4]| fields.map(f64::to_bits))
}

/// Capture the eight population and run counts of the exact committed fit.
fn report_counts(report: &time_core::ConditionedHistoryReport) -> [usize; 8] {
    [
        report.start(),
        report.minimum(),
        report.decision_start(),
        report.decision_count(),
        report.decision_runs(),
        report.fitted_runs(),
        report.critical_runs(),
        report.degrees_of_freedom(),
    ]
}

/// Attempt one refused append on a fitted owner and inspect it before any retry.
/// # Errors
/// Reject a missing report or committed precision.
/// # Panics
/// Require the exact cause, both original slices, precision and every report field.
fn assert_append_refused(
    history: &mut time_core::ConditionedHistory,
    row: ExactObservationRow,
    precision: f64,
    expected: time_core::ConditionedHistoryError,
) -> TestResult {
    let decision: Vec<RowSnapshot> = snapshot(history.decision_rows());
    let current: Vec<RowSnapshot> = snapshot(history.original_rows());
    let prior_minimum: usize = history.configured_minimum();
    let prior_precision: f64 = history
        .current_precision_seconds()
        .ok_or("missing precision")?;
    let prior: &time_core::ConditionedHistoryReport = history.report().ok_or("missing report")?;
    let prior_counts: [usize; 8] = report_counts(prior);
    let stop: ConditionedSelectionStop = prior.stop();
    let enclosures: [[u64; 4]; 5] = report_enclosures(prior);

    assert_eq!(history.prepare_append(row, precision).err(), Some(expected));
    assert_eq!(history.configured_minimum(), prior_minimum);
    assert_eq!(snapshot(history.decision_rows()), decision);
    assert_eq!(snapshot(history.original_rows()), current);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(prior_precision.to_bits())
    );
    let after: &time_core::ConditionedHistoryReport = history.report().ok_or("lost report")?;
    assert_eq!(report_counts(after), prior_counts);
    assert_eq!(after.stop(), stop);
    assert_eq!(report_enclosures(after), enclosures);
    Ok(())
}

/// The pulse at 63 has weight 1/16 after replacement. At 64 the exact
/// correction, rate and SSE are 217/56382720, 61/676592640 and
/// 41137/692830863360. The weighted centered sum is 21143520/1009.
/// C27's rational brackets include the roots of the two variances.
/// Separately round each chronological point operation, including the
/// rate root used for phase error, then bound each gap to the exact target.
const REPLACEMENT_FACTS: [ScalarFact; 5] = [
    fact(
        0x3ed0_2481_bff9_d35c,
        0x3ed0_2481_bff9_d35d,
        0x3ed0_2481_bff9_d35e,
        0x3b91_e631_954b_7082,
    ),
    fact(
        0x3e78_3396_16c5_9689,
        0x3e78_3396_16c5_968a,
        0x3e78_3396_16c5_968b,
        0x3b3d_1ee9_fe1b_5fed,
    ),
    fact(
        0x3e6f_e078_9930_c286,
        0x3e6f_e078_9930_c285,
        0x3e6f_e078_9930_c286,
        0x3ac7_98da_f6a9_8181,
    ),
    fact(
        0x3e8c_b15e_8ba3_dc26,
        0x3e8c_b15e_8ba3_dc26,
        0x3e8c_b15e_8ba3_dc27,
        0x3b20_58d4_917a_f8da,
    ),
    fact(
        0x3ee0_7e22_ba09_354b,
        0x3ee0_7e22_ba09_354b,
        0x3ee0_7e22_ba09_354c,
        0x3b87_77c7_f328_a640,
    ),
];

/// Old precision 1/4 gives divisor 121/16 on the pulse. Reusing it after
/// eviction would give rate 61/321168960. Recomputing with stale precision
/// 1/2 would give 61/171101184. Neither is the new rate at 1/4.
/// # Errors
/// Propagate checked row, warmup, replacement or report failures.
/// # Panics
/// Require victim-key and quality refusals, cancellation without publication,
/// and a successful retry with every statistic from the new population.
#[test]
fn conditioned_append_replaces_full_population() -> TestResult {
    use ConditionedSelectionStop::MinimumFallback;
    use time_core::{ConditionedHistoryError, WindowVarianceError, WindowVarianceStage};

    let seconds: Vec<u64> = (0_u64..=64).collect();
    let mut phases: [i128; 65] = [0; 65];
    phases[63] = DENOMINATOR / 1024;
    let mut distances: [f64; 65] = [2.0; 65];
    distances[0] = 1.0;
    distances[63] = 3.0;
    let input: Vec<ExactObservationRow> = seconds_rows(&seconds, &phases, &distances)?;
    let (incoming, prior): (&ExactObservationRow, &[ExactObservationRow]) =
        input.split_last().ok_or("replacement")?;
    let replacement: &[ExactObservationRow] = input.get(1..).ok_or("replacement rows")?;
    let duplicate: ExactObservationRow =
        ExactObservationRow::new(context(), NonZeroU64::MIN, 64_000_000_000, false, 0, 2.0)?;
    let overflow: ExactObservationRow = ExactObservationRow::new(
        context(),
        incoming.observation_key(),
        64_000_000_000,
        false,
        0,
        f64::MAX,
    )?;
    for (precision, prior_rate) in [
        (0.25, 0x3ea2_c1db_c885_8942_u64),
        (0.5, 0x3ea1_14d4_d9e9_90f0),
    ] {
        let mut history: time_core::ConditionedHistory =
            fill_conditioned_history(prior, precision)?;
        let before: [[u64; 4]; 5] =
            full_history_bits(&history, prior, precision, 3, MinimumFallback)?;
        assert_eq!(before[1][0], prior_rate);
        for (row, cause) in [
            (duplicate, ConditionedHistoryError::DuplicateObservationKey),
            (
                overflow,
                ConditionedHistoryError::Window(ConditionedWindowError::Quality {
                    cause: WindowVarianceError::Arithmetic {
                        stage: WindowVarianceStage::Ratio,
                    },
                }),
            ),
        ] {
            assert_eq!(history.prepare_append(row, 0.25).err(), Some(cause));
            assert_eq!(
                full_history_bits(&history, prior, precision, 3, MinimumFallback)?,
                before
            );
        }
        {
            let pending: time_core::PreparedConditionedAppend<'_> =
                history.prepare_append(*incoming, 0.25)?;
            assert_eq!(pending.input_prefix(), 0);
            assert_eq!(snapshot(pending.input_rows()), snapshot(replacement));
        }
        assert_eq!(
            full_history_bits(&history, prior, precision, 3, MinimumFallback)?,
            before
        );
        history.prepare_append(*incoming, 0.25)?.commit();
        let after: [[u64; 4]; 5] =
            full_history_bits(&history, replacement, 0.25, 4, MinimumFallback)?;
        for (bits, expected) in after.into_iter().zip(REPLACEMENT_FACTS) {
            let fields: [f64; 4] = bits.map(f64::from_bits);
            assert_scalar(fields, expected);
            // All targets are positive and strictly between adjacent floats.
            // The larger endpoint gap is nonzero and must round outward.
            let [point, lower, upper, radius]: [f64; 4] = fields;
            assert!(lower > 0.0);
            let gap: f64 = (point - lower).max(upper - point);
            assert_eq!(radius.to_bits(), gap.next_up().to_bits());
        }
    }
    Ok(())
}

/// The near-center reference at 33 seconds plus one ns has weight 2^-1024.
/// After staging eviction for 96 seconds the other rows average 33 seconds.
/// Scaling the remaining ns by 1/128 leaves a positive weighted difference
/// whose second product rounds to zero. At 97 seconds the product survives.
/// # Errors
/// Propagate checked row, warmup, report and recovery failures.
/// # Panics
/// Require the late failure at combined index 32 to preserve every original,
/// then commit exactly one replacement with a zero line and zero enclosures.
#[test]
fn conditioned_append_preserves_late_failure() -> TestResult {
    use ConditionedSelectionStop::RunsPassed;
    use time_core::ConditionedHistoryError;

    let mut references: Vec<(u64, bool)> = (0_u64..64)
        .map(|second: u64| (second * 1_000_000_000, false))
        .collect();
    references[33].0 += 1;
    references.push((97_000_000_000, false));
    let mut distances: [f64; 65] = [1.0; 65];
    distances[33] = LARGE_DISTANCE;
    let input: Vec<ExactObservationRow> = rows(&references, &[0; 65], &distances)?;
    let (retry, prior): (&ExactObservationRow, &[ExactObservationRow]) =
        input.split_last().ok_or("retry")?;
    let mut history: time_core::ConditionedHistory = fill_conditioned_history(prior, 1.0)?;
    assert_eq!(
        full_history_bits(&history, prior, 1.0, 64, RunsPassed)?,
        [[0; 4]; 5]
    );
    let refused: ExactObservationRow = ExactObservationRow::new(
        context(),
        retry.observation_key(),
        96_000_000_000,
        false,
        0,
        1.0,
    )?;
    let source: ConditionedFitError = ConditionedFitError::Arithmetic {
        stage: ConditionedFitStage::Geometry,
        index: Some(32),
        operation: ConditionedFitOperation::Multiply,
        issue: ConditionedFitIssue::PointUnderflow,
    };
    assert_eq!(
        history.prepare_append(refused, 1.0).err(),
        Some(ConditionedHistoryError::Selection(
            ConditionedSelectionError::Candidate { start: 0, source }
        ))
    );
    assert_eq!(
        full_history_bits(&history, prior, 1.0, 64, RunsPassed)?,
        [[0; 4]; 5]
    );
    let replacement: &[ExactObservationRow] = input.get(1..).ok_or("retry rows")?;
    let pending: time_core::PreparedConditionedAppend<'_> = history.prepare_append(*retry, 1.0)?;
    assert_eq!(pending.input_prefix(), 0);
    assert_eq!(snapshot(pending.input_rows()), snapshot(replacement));
    pending.commit();
    assert_eq!(
        full_history_bits(&history, replacement, 1.0, 64, RunsPassed)?,
        [[0; 4]; 5]
    );
    Ok(())
}

/// At quarter-second spacing the m=6 pulse in `conditioned_selection_preserves_failure`
/// leaves one least subnormal of residual variance at precision one. Division by
/// the total weight of two ties to zero after the rate calculation succeeds.
/// With unit weights the pulse has zero sum and first moment, so the fitted line
/// is zero both before and after adding the final zero.
/// # Errors
/// Propagate checked construction, warmup, missing report or retry failures.
/// # Panics
/// Require terminal refusal without publication and a single commit on retry.
#[test]
fn conditioned_append_preserves_terminal_error() -> TestResult {
    use time_core::{ConditionedHistory, ConditionedHistoryError};

    let c: i128 = 6 * (DENOMINATOR >> 28);
    let amplitude: f64 = 6.0 / 268_435_456.0;
    let input: Vec<ExactObservationRow> = rows(
        &[
            (0, false),
            (250_000_000, false),
            (500_000_000, false),
            (750_000_000, false),
            (1_000_000_000, false),
        ],
        &[0, c, -2 * c, c, 0],
        &[1.0, LARGE_DISTANCE, LARGE_DISTANCE, LARGE_DISTANCE, 1.0],
    )?;
    let (last, prior): (&ExactObservationRow, &[ExactObservationRow]) =
        input.split_last().ok_or("missing final pulse row")?;
    let mut history: ConditionedHistory = ConditionedHistory::new(context(), 3)?;
    for &row in prior {
        history.prepare_append(row, LARGE_DISTANCE)?.commit();
    }
    assert_eq!(snapshot(history.decision_rows()), snapshot(prior));
    assert_eq!(snapshot(history.original_rows()), snapshot(prior));
    let initial: &time_core::ConditionedHistoryReport = history.report().ok_or("prior pulse")?;
    assert_eq!(
        initial.phase_correction_seconds().value().to_bits(),
        (-amplitude).to_bits()
    );
    let source: ConditionedFitError = ConditionedFitError::Arithmetic {
        stage: ConditionedFitStage::PhaseStandardError,
        index: None,
        operation: ConditionedFitOperation::Divide,
        issue: ConditionedFitIssue::PointUnderflow,
    };
    assert_append_refused(
        &mut history,
        *last,
        1.0,
        ConditionedHistoryError::Selection(ConditionedSelectionError::Candidate {
            start: 0,
            source,
        }),
    )?;
    let pending: time_core::PreparedConditionedAppend<'_> =
        history.prepare_append(*last, LARGE_DISTANCE)?;
    assert_eq!(pending.input_prefix(), 0);
    assert_eq!(snapshot(pending.input_rows()), snapshot(&input));
    pending.commit();
    assert_eq!(snapshot(history.decision_rows()), snapshot(&input));
    assert_eq!(snapshot(history.original_rows()), snapshot(&input));
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(LARGE_DISTANCE.to_bits())
    );
    let report: &time_core::ConditionedHistoryReport = history.report().ok_or("retry pulse")?;
    assert_eq!(history.configured_minimum(), 3);
    assert_eq!(report.minimum(), 3);
    assert_eq!(report.stop(), ConditionedSelectionStop::RunsPassed);
    assert_eq!(report.decision_runs(), 5);
    assert_eq!(report.fitted_runs(), 5);
    assert_eq!(report.degrees_of_freedom(), 3);
    assert_eq!(report.phase_correction_seconds().value().to_bits(), 0);
    assert_eq!(report.frequency_ratio().value().to_bits(), 0);
    assert_eq!(
        report.weighted_seconds_squared().value().to_bits(),
        (6.0 * amplitude * amplitude).to_bits()
    );
    assert!(report.phase_standard_error().lower() > 0.0);
    assert!(report.rate_standard_error().lower() > 0.0);
    Ok(())
}

/// Form the first nine observations of the independent C27 trajectory and its continuation.
/// # Errors
/// Propagate construction or bounded index conversion failure.
fn append_trajectory(values: &[i128]) -> TestResult<Vec<ExactObservationRow>> {
    let phases: Vec<i128> = values
        .iter()
        .map(|value: &i128| value * (DENOMINATOR / 1024))
        .collect();
    let seconds: Vec<u64> = (0..u64::try_from(values.len())?).collect();
    seconds_rows(&seconds, &phases, &vec![1.0; values.len()])
}

/// C27's separate normal equations predict the original input indexes at every prune.
/// # Errors
/// Propagate construction, preparation and missing-report failures.
/// # Panics
/// Each preparation must expose all contributors. Abandoning it cannot prune
/// the owner, including on the operation immediately following a prior prune.
#[test]
fn conditioned_append_prunes_after_commit() -> TestResult {
    use ConditionedSelectionStop::{MinimumFallback, RunsPassed};
    check_projected_pruned_weights()?;
    let input: Vec<ExactObservationRow> =
        append_trajectory(&[0, 0, 35, 49, 42, 43, 25, 16, 9, 4, 1, 0, 0])?;
    for floor in [3, 5] {
        let mut history: time_core::ConditionedHistory =
            time_core::ConditionedHistory::new(context(), floor)?;
        for (index, &row) in input.iter().enumerate() {
            // The 13th preparation starts at original index four or two.
            let prior: usize = if index == 12 {
                if floor == 3 { 4 } else { 2 }
            } else {
                0
            };
            let prefix: usize = match index {
                9..=11 => 4,
                12 if floor == 3 => 4,
                12 => 5,
                _ => 0,
            };
            let old: Vec<RowSnapshot> = snapshot(&input[prior..index]);
            {
                let trial: time_core::PreparedConditionedAppend<'_> =
                    history.prepare_append(row, 0.25)?;
                assert_eq!(
                    snapshot(trial.input_rows()),
                    snapshot(&input[prior..=index])
                );
                assert_eq!(trial.input_prefix(), prefix);
                assert_eq!(format!("{trial:?}"), "PreparedConditionedAppend { .. }");
            }
            assert_eq!(snapshot(history.decision_rows()), old);
            assert_eq!(history.retained_prefix(), prefix);
            assert_eq!(history.report().is_some(), index >= 3);
            history.prepare_append(row, 0.25)?.commit();
            let (decision, fitted, stop): (usize, usize, ConditionedSelectionStop) = match index {
                0..=7 => (0, 0, RunsPassed),
                8..=10 => (0, 4, RunsPassed),
                11 if floor == 3 => (4, 8, RunsPassed),
                11 => (2, 7, MinimumFallback),
                12 if floor == 3 => (5, 9, RunsPassed),
                12 => (3, 8, MinimumFallback),
                _ => return Err("unexpected trajectory step".into()),
            };
            assert_eq!(
                snapshot(history.decision_rows()),
                snapshot(&input[decision..=index])
            );
            assert_eq!(
                snapshot(history.original_rows()),
                snapshot(&input[fitted..=index])
            );
            assert_eq!(history.retained_prefix(), fitted - decision);
            assert_eq!(history.sample_count(), index + 1 - fitted);
            let Some(report): Option<&time_core::ConditionedHistoryReport> = history.report()
            else {
                assert!(index < 2);
                continue;
            };
            assert!(index >= 2);
            assert_eq!(format!("{report:?}"), "ConditionedHistoryReport { .. }");
            assert_eq!(report.start(), fitted - prior);
            assert_eq!(report.decision_start(), decision - prior);
            assert_eq!(report.decision_count(), index + 1 - decision);
            assert_eq!(report.minimum(), floor.min(index + 1 - prior - prefix));
            assert_eq!(report.stop(), stop);
            assert_eq!(report.degrees_of_freedom(), index - 1 - fitted);
            if index == 11 {
                let (phase_units, rate_units, energy): (f64, f64, f64) = if floor == 3 {
                    (-1.0, -3.0, 4.0)
                } else {
                    (-2.0, -4.0, 14.0)
                };
                let correction: ConditionedPhaseSeconds = report.phase_correction_seconds();
                let slope: ConditionedRateRatio = report.frequency_ratio();
                let sum: ConditionedWeightedSecondsSquared = report.weighted_seconds_squared();
                assert!(
                    correction.lower() <= phase_units / 1024.0
                        && phase_units / 1024.0 <= correction.upper()
                );
                assert!(
                    slope.lower() <= rate_units / 1024.0 && rate_units / 1024.0 <= slope.upper()
                );
                assert!(sum.lower() <= energy / 1_048_576.0 && energy / 1_048_576.0 <= sum.upper());
            }
        }
    }
    Ok(())
}

/// Alternating large phases after the ninth row keep the fitted start at
/// second four through the 68th observation. At 69 it must advance to five.
/// Key one still belongs to the decision prefix when row 65 arrives.
/// # Errors
/// Propagate admission errors or an unexpectedly absent terminal report.
/// # Panics
/// The declared decision prefix must shrink before the first fitted eviction.
/// The full-store run counts use independent centered rational residual signs.
#[test]
fn conditioned_append_evicts_auxiliary_before_current() -> TestResult {
    let mut values: Vec<i128> = vec![0, 0, 35, 49, 42, 43, 25, 16, 9];
    values.extend((9_usize..69).map(|i: usize| if i % 2 == 1 { 64 } else { -64 }));
    let input: Vec<ExactObservationRow> = append_trajectory(&values)?;
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 3)?;
    for (index, &row) in input.iter().enumerate() {
        let first: usize = (index + 1).saturating_sub(64);
        let prior_start: usize = if index < 9 { 0 } else { 4 };
        let fitted: usize = if index < 8 { 0 } else { 4.max(first) };
        let precision: f64 = if index == 64 { 0.5 } else { 0.25 };
        if index == 64 {
            // Only the key differs from the retry. Checking after eviction or
            // checking just the current rows would miss this duplicate.
            assert_eq!(row.observation_key().get(), 65);
            let duplicate: ExactObservationRow = ExactObservationRow::new(
                context(),
                NonZeroU64::MIN,
                row.reference_whole_ns(),
                row.reference_half(),
                row.corrected_phase_numerator(),
                row.peer_distance_seconds(),
            )?;
            assert_append_refused(
                &mut history,
                duplicate,
                precision,
                time_core::ConditionedHistoryError::DuplicateObservationKey,
            )?;
        }
        let prepared: time_core::PreparedConditionedAppend<'_> =
            history.prepare_append(row, precision)?;
        assert_eq!(prepared.input_prefix(), prior_start.saturating_sub(first));
        assert_eq!(
            snapshot(prepared.input_rows()),
            snapshot(&input[first..=index])
        );
        prepared.commit();
        assert_eq!(
            snapshot(history.original_rows()),
            snapshot(&input[fitted..=index])
        );
        assert_eq!(
            snapshot(history.decision_rows()),
            snapshot(&input[first..=index])
        );
        assert_eq!(history.retained_prefix(), fitted - first);
        assert_eq!(
            history.current_precision_seconds().map(f64::to_bits),
            Some(precision.to_bits())
        );
        if index >= 63 {
            let report: &time_core::ConditionedHistoryReport =
                history.report().ok_or("missing 64-row report")?;
            assert_eq!(history.configured_minimum(), 3);
            assert_eq!(report.minimum(), 3);
            assert_eq!(report.decision_count(), 64);
            assert_eq!(report.decision_start(), 0);
            assert_eq!(report.start(), fitted - first);
            assert_eq!(report.critical_runs(), 26);
            assert_eq!(report.decision_runs(), [56, 59, 57, 60, 59, 60][index - 63]);
            assert_eq!(report.fitted_runs(), [55, 58, 57, 60, 59, 60][index - 63]);
        }
    }
    Ok(())
}

/// Check all six declarations, retained keys, exact midpoint order and warmup.
/// # Errors
/// Propagate any unexpected refusal or missing typed error source.
/// # Panics
/// Require a precise bounded cause, prior state survival and a legal retry.
#[test]
fn conditioned_append_refuses_crossed_inputs() -> TestResult {
    use time_core::{ConditionedHistory, ConditionedHistoryError};
    for minimum in [0, 1, 2, 65, usize::MAX] {
        assert_eq!(
            ConditionedHistory::new(context(), minimum).err(),
            Some(ConditionedHistoryError::Selection(
                ConditionedSelectionError::InvalidMinimum
            ))
        );
    }
    let mut history: ConditionedHistory = ConditionedHistory::new(context(), 3)?;
    assert!(history.decision_rows().is_empty());
    assert!(history.original_rows().is_empty());
    assert!(history.newest_row().is_none());
    assert!(history.current_precision_seconds().is_none());
    assert!(history.report().is_none());
    assert_eq!(format!("{history:?}"), "ConditionedHistory { .. }");
    let one: NonZeroU64 = NonZeroU64::MIN;
    let two: NonZeroU64 = NonZeroU64::new(2).ok_or("second key")?;
    let first: ExactObservationRow = ExactObservationRow::new(context(), one, 8, false, 9, 1.0)?;
    for precision in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let error: ConditionedHistoryError = history
            .prepare_append(first, precision)
            .err()
            .ok_or("invalid precision accepted")?;
        assert_eq!(
            error,
            ConditionedHistoryError::Window(ConditionedWindowError::InvalidPrecision)
        );
        assert_eq!(
            error.source().and_then(
                |cause: &(dyn Error + 'static)| cause.downcast_ref::<ConditionedWindowError>()
            ),
            Some(&ConditionedWindowError::InvalidPrecision)
        );
        assert!(history.original_rows().is_empty());
    }
    check_warmup_refusals(one, two)?;
    history.prepare_append(first, 0.5)?.commit();
    for i in 0..6 {
        let mut fields: [NonZeroU64; 6] = [one; 6];
        fields[i] = two;
        let [source, config, association, clock, mapping, path]: [NonZeroU64; 6] = fields;
        let other: DeclaredObservationContext =
            DeclaredObservationContext::new(source, config, association, clock, mapping, path);
        let crossed: ExactObservationRow = ExactObservationRow::new(other, one, 8, false, 9, 1.0)?;
        assert_eq!(
            history.prepare_append(crossed, 0.0).err(),
            Some(ConditionedHistoryError::ContextMismatch)
        );
    }
    assert_eq!(
        history.prepare_append(first, 0.0).err(),
        Some(ConditionedHistoryError::DuplicateObservationKey)
    );
    for time in [7, 8] {
        let prior: ExactObservationRow =
            ExactObservationRow::new(context(), two, time, false, 10, 1.0)?;
        assert_eq!(
            history.prepare_append(prior, 0.25).err(),
            Some(ConditionedHistoryError::NonIncreasingReference)
        );
    }
    let next: ExactObservationRow = ExactObservationRow::new(context(), two, 8, true, 10, 1.0)?;
    assert_eq!(
        history.prepare_append(next, -0.0).err(),
        Some(ConditionedHistoryError::Window(
            ConditionedWindowError::InvalidPrecision
        ))
    );
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(0.5_f64.to_bits())
    );
    assert_eq!(snapshot(history.decision_rows()), snapshot(&[first]));
    history.prepare_append(next, 0.25)?.commit();
    assert_eq!(snapshot(history.original_rows()), snapshot(&[first, next]));
    assert!(history.report().is_none());
    Ok(())
}

/// Trigger two different rounded quality failures after valid precision admission.
/// # Errors
/// Propagate failed fixture construction or an unexpected warmup refusal.
/// # Panics
/// Each failure must keep every preceding row and the previous precision intact.
fn check_warmup_refusals(one: NonZeroU64, two: NonZeroU64) -> TestResult {
    use time_core::{
        ConditionedHistory, ConditionedHistoryError, WindowVarianceError, WindowVarianceStage,
    };
    let mut history: ConditionedHistory = ConditionedHistory::new(context(), 3)?;
    let first: ExactObservationRow =
        ExactObservationRow::new(context(), one, 8, false, 9, f64::MAX)?;
    let second: ExactObservationRow =
        ExactObservationRow::new(context(), two, 8, true, 10, f64::MAX)?;
    for (row, precision, stage) in [
        (first, f64::MAX, WindowVarianceStage::Threshold),
        (second, 0.25, WindowVarianceStage::MedianSum),
    ] {
        assert_eq!(
            history.prepare_append(row, precision).err(),
            Some(ConditionedHistoryError::Window(
                ConditionedWindowError::Quality {
                    cause: WindowVarianceError::Arithmetic { stage }
                }
            ))
        );
        assert!(history.report().is_none());
        if stage == WindowVarianceStage::Threshold {
            assert!(history.decision_rows().is_empty());
            assert!(history.current_precision_seconds().is_none());
            history.prepare_append(first, 1.0)?.commit();
        }
    }
    assert_eq!(snapshot(history.decision_rows()), snapshot(&[first]));
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(1.0_f64.to_bits())
    );
    let retry: ExactObservationRow = ExactObservationRow::new(context(), two, 8, true, 10, 1.0)?;
    // With MAX precision, 1 + MAX rounds to MAX and both divisors are one.
    history.prepare_append(retry, f64::MAX)?.commit();
    assert_eq!(snapshot(history.original_rows()), snapshot(&[first, retry]));
    Ok(())
}

/// Commit x = (−3, −1.5, 0) seconds relative to an exact newest midpoint.
/// The median and minimum distance are one. With precision one, only the
/// last divisor differs, giving weights (1, 1, 1/4).
/// # Errors
/// Propagate a short chart, row, conditioning or publication failure.
fn projection_history(
    newest: u64,
    half: bool,
    phases: &[i128; 3],
) -> TestResult<time_core::ConditionedHistory> {
    let first: u64 = newest.checked_sub(3_000_000_000).ok_or("short chart")?;
    let input: Vec<ExactObservationRow> = rows(
        &[(first, half), (first + 1_500_000_000, half), (newest, half)],
        phases,
        &[1.0, 1.0, 3.0],
    )?;
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 3)?;
    for row in input {
        history.prepare_append(row, 1.0)?.commit();
    }
    Ok(history)
}

/// Preserve the point, both endpoints and the total arithmetic bound.
fn phase_error(value: ConditionedPhaseStandardError) -> [f64; 4] {
    [
        value.value(),
        value.lower(),
        value.upper(),
        value.absolute_error(),
    ]
}

/// An eight-row fallback after the minimum distance leaves the fitted suffix.
/// In units of 1/1024 s the suffix has total weight 5, time mean -7/2 s
/// and SSE 315/2 on six degrees of freedom. At +4 s the original variance
/// is 123/2 in squared units. Rebuilding the weights would give 13325/196.
/// # Errors
/// Propagate an observation, append, report or projection failure.
/// # Panics
/// Require the actual fallback and the original weighted prediction.
fn check_projected_pruned_weights() -> TestResult {
    let input: Vec<ExactObservationRow> = seconds_rows(
        &[0, 1, 2, 3, 4, 5, 6, 7, 8],
        &[1_i128, 4, 4, -1, -6, -1, -6, 4, 14].map(|n: i128| n * (DENOMINATOR / 1024)),
        &[1.0, 2.0, 3.0, 3.0, 2.0, 3.0, 2.0, 2.0, 3.0],
    )?;
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 8)?;
    for row in input {
        history.prepare_append(row, 1.0)?.commit();
    }
    assert_eq!(history.retained_prefix(), 1);
    assert_eq!(history.sample_count(), 8);
    let view: ConditionedProjection<'_> = history.project(
        context(),
        MonotonicNs::new(12_000_000_000),
        horizon(4_000_000_000)?,
    )?;
    assert_eq!(
        view.report().stop(),
        ConditionedSelectionStop::MinimumFallback
    );
    assert_eq!(view.report().degrees_of_freedom(), 6);
    assert_scalar(
        phase_error(view.phase_standard_error()),
        fact(
            0x3f7f_5e67_fdcb_df44,
            0x3f7f_5e67_fdcb_df43,
            0x3f7f_5e67_fdcb_df44,
            0x3c18_af06_1849_d6fc,
        ),
    );
    Ok(())
}

/// Convert the independent nonnegative horizon to its monotonic unit.
/// # Errors
/// Propagate a refused monotonic difference.
fn horizon(ns: u64) -> TestResult<MonotonicDurationNs> {
    Ok(MonotonicNs::new(ns).duration_since(MonotonicNs::new(0))?)
}

/// The weighted means are −2 s and −4/1024 s. Centered sums 9/4
/// and 18/1024 give b = 1/128 and a = 3/256. Keep the near-limit
/// absolute anchor separate even when the evaluated phase exceeds i128.
/// # Errors
/// Propagate failed construction, missing observations and projection errors.
/// # Panics
/// Require both signs, origin translation, the exact half tick and the
/// independent rational and nearest-even results at two different instants.
#[test]
fn conditioned_projection_keeps_exact_anchor() -> TestResult {
    const U: i128 = DENOMINATOR / 1024;
    const BASE: i128 = i128::MAX - 6 * U;
    let tiny: ScalarFact = fact(
        0x3f88_0000_0022_5c18,
        0x3f88_0000_0022_5c17,
        0x3f88_0000_0022_5c18,
        0x3c17_d929_6b4d_19d3,
    );
    let far: ScalarFact = fact(
        0x3f88_0400_0000_0000,
        0x3f88_0400_0000_0000,
        0x3f88_0400_0000_0000,
        0,
    );
    for origin in [3_000_000_000, u64::MAX - 976_563] {
        for sign in [1_i128, -1] {
            let phases: [i128; 3] = [BASE - 15 * U, BASE + 6 * U, BASE].map(|n| sign * n);
            let history: time_core::ConditionedHistory = projection_history(origin, true, &phases)?;
            let newest: &ExactObservationRow = history.newest_row().ok_or("missing newest")?;
            let report: &time_core::ConditionedHistoryReport =
                history.report().ok_or("missing fit")?;
            assert_eq!(
                history
                    .project(context(), MonotonicNs::new(origin), horizon(0)?)
                    .err()
                    .ok_or("expected projection refusal")?,
                ConditionedProjectionError::BeforeAnchor
            );
            // The first elapsed time is 1/2 ns, the second is 1/1024 s.
            for (step, ticks, expected) in [(1, 1_u128, tiny), (976_563, 1_953_125, far)] {
                let at: MonotonicNs = MonotonicNs::new(origin + step);
                let view: ConditionedProjection<'_> =
                    history.project(context(), at, horizon(step)?)?;
                assert!(ptr::eq(view.newest_row(), newest));
                assert!(ptr::eq(view.report(), report));
                assert_eq!(view.newest_row().corrected_phase_numerator(), sign * BASE);
                assert_eq!(view.projected_at(), at);
                assert_eq!(view.elapsed().sign(), RationalSign::Positive);
                assert_eq!(view.elapsed().denominator().get(), 2_000_000_000);
                assert_eq!(view.elapsed().numerator_magnitude(), ticks);
                // V(t) = (180 + 144t + 36t²) / 2^20 for either phase sign.
                let uncertainty: ScalarFact = if ticks == 1 {
                    fact(
                        0x3f8a_d533_697a_fb95,
                        0x3f8a_d533_697a_fb94,
                        0x3f8a_d533_697a_fb95,
                        0x3c10_b084_1e6f_dff5,
                    )
                } else {
                    fact(
                        0x3f8a_d7e2_5d83_c22d,
                        0x3f8a_d7e2_5d83_c22c,
                        0x3f8a_d7e2_5d83_c22d,
                        0x3c2b_ec44_f83d_1c59,
                    )
                };
                assert_scalar(phase_error(view.phase_standard_error()), uncertainty);
                assert_scalar(
                    phase(view.phase_correction_seconds()),
                    if sign < 0 {
                        reflected(expected)
                    } else {
                        expected
                    },
                );
                assert_eq!(
                    history
                        .project(context(), at, horizon(step - 1)?)
                        .err()
                        .ok_or("expected projection refusal")?,
                    ConditionedProjectionError::BeyondHorizon
                );
            }
        }
    }
    Ok(())
}

/// One raw unit beyond 3/1024 disappears from the binary64 inputs.
/// Weighted normal equations give b = −4/(9D), a = 1/256 − 4/(9D).
/// The point slope rounds to zero. Advancing 2^34 seconds still moves
/// the exact line beyond its original intercept interval.
/// # Errors
/// Propagate rejected observations, intervals or missing reports.
/// # Panics
/// Require the 65-bit span, the hidden rate contribution and the exact cutoff.
#[test]
fn conditioned_projection_encloses_hidden_rate() -> TestResult {
    const SPAN: u64 = (1_u64 << 34) * 1_000_000_000;
    const U: i128 = DENOMINATOR / 1024;
    let history: time_core::ConditionedHistory =
        projection_history(u64::MAX - SPAN, false, &[3 * U + 1, 6 * U, 0])?;
    let at: MonotonicNs = MonotonicNs::new(u64::MAX);
    assert_eq!(
        history
            .project(context(), at, horizon(SPAN - 1)?)
            .err()
            .ok_or("expected projection refusal")?,
        ConditionedProjectionError::BeyondHorizon
    );
    let view: ConditionedProjection<'_> = history.project(context(), at, horizon(SPAN)?)?;
    assert_eq!(
        view.elapsed().numerator_magnitude(),
        34_359_738_368_000_000_000
    );
    assert_eq!(view.elapsed().absolute_roundoff_seconds().to_bits(), 0);
    assert_eq!(view.report().frequency_ratio().value().to_bits(), 0);
    // p = 15099490964026163 / 3865470566400000000.
    let truth: ScalarFact = fact(
        0x3f70_0000_0000_0000,
        0x3f6f_ffff_85d5_00a9,
        0x3f6f_ffff_85d5_00aa,
        0x3e0e_8abf_d5a2_03b9,
    );
    assert!(
        view.report().phase_correction_seconds().lower() > f64::from_bits(truth.target_ceiling)
    );
    assert_scalar(phase(view.phase_correction_seconds()), truth);

    // The computed rate error is a power of two (2/1024). The rounded
    // interval one ns before the limit has the same point but a wider
    // upper bound even after multiplication, squaring and rooting.
    let earlier: ConditionedProjection<'_> =
        history.project(context(), MonotonicNs::new(u64::MAX - 1), horizon(SPAN)?)?;
    assert_eq!(
        earlier.phase_standard_error().value().to_bits(),
        view.phase_standard_error().value().to_bits()
    );
    assert!(earlier.phase_standard_error().upper() > view.phase_standard_error().upper());

    // Conversely, with b = 1/128, one additional ns beyond 2^34 s
    // disappears from the point. Its half-ULP time bound is 2^-19 s.
    // Propagating it must expand the upper endpoint despite equal points.
    let line: time_core::ConditionedHistory =
        projection_history(3_000_000_000, false, &[-15 * U, 6 * U, 0])?;
    let limit: MonotonicDurationNs = horizon(SPAN + 1)?;
    let exact: ConditionedProjection<'_> =
        line.project(context(), MonotonicNs::new(SPAN + 3_000_000_000), limit)?;
    let rounded: ConditionedProjection<'_> =
        line.project(context(), MonotonicNs::new(SPAN + 3_000_000_001), limit)?;
    assert_eq!(
        exact.elapsed().numerator_magnitude() + 2,
        rounded.elapsed().numerator_magnitude()
    );
    assert_eq!(
        exact.elapsed().seconds().to_bits(),
        rounded.elapsed().seconds().to_bits()
    );
    assert_eq!(exact.elapsed().absolute_roundoff_seconds().to_bits(), 0);
    assert_eq!(
        rounded.elapsed().absolute_roundoff_seconds().to_bits(),
        0x3ec0_0000_0000_0000
    );
    assert_eq!(
        exact.phase_correction_seconds().value().to_bits(),
        rounded.phase_correction_seconds().value().to_bits()
    );
    assert!(rounded.phase_correction_seconds().upper() > exact.phase_correction_seconds().upper());
    // For a rate error of 6/1024 the final roots can round to the same
    // endpoint. Require containment for each distinct rational target.
    assert!(rounded.phase_standard_error().upper() >= exact.phase_standard_error().upper());
    assert!(rounded.phase_standard_error().lower() <= exact.phase_standard_error().lower());
    assert_scalar(
        phase_error(exact.phase_standard_error()),
        fact(
            0x4198_0000_000c_0000,
            0x4198_0000_000c_0000,
            0x4198_0000_000c_0001,
            0x3d47_ffff_fff4_0001,
        ),
    );
    assert_scalar(
        phase_error(rounded.phase_standard_error()),
        fact(
            0x4198_0000_000c_0000,
            0x4198_0000_000c_0000,
            0x4198_0000_000c_0001,
            0x3d9a_8511_dc39_e1e0,
        ),
    );
    check_hidden_phase_error()
}

/// Distinguish zero computed residuals from a truly exact fit.
/// # Errors
/// Propagate any observation, publication or projection error.
/// # Panics
/// Require the positive exact uncertainty inside the arithmetic interval.
fn check_hidden_phase_error() -> TestResult {
    const SPAN: u64 = (1_u64 << 34) * 1_000_000_000;
    const U: i128 = DENOMINATOR / 1024;
    // One raw numerator unit disappears when conditioning a perfect line.
    // The exact error at 2^34 seconds is still strictly positive.
    for perturbation in [-1_i128, 0, 1] {
        let hidden: time_core::ConditionedHistory =
            weighted_projection_history(&[-5 * U + perturbation, -4 * U, 0])?;
        let projected: ConditionedProjection<'_> = hidden.project(
            context(),
            MonotonicNs::new(SPAN + 5_000_000_000),
            horizon(SPAN)?,
        )?;
        let expected: ScalarFact = if perturbation == 0 {
            fact(0, 0, 0, 0)
        } else {
            fact(
                0,
                0x3e02_533f_e6a2_2711,
                0x3e02_533f_e6a2_2712,
                0x3e02_533f_e6a2_2712,
            )
        };
        assert_scalar(phase_error(projected.phase_standard_error()), expected);
    }
    Ok(())
}

/// Use x = [-5, -4, 0] and inverse divisors [1, 1, 1/4].
/// # Errors
/// Propagate any failure constructing and committing these three rows.
fn weighted_projection_history(phases: &[i128; 3]) -> TestResult<time_core::ConditionedHistory> {
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 3)?;
    for row in seconds_rows(&[0, 1, 5], phases, &[1.0, 1.0, 3.0])? {
        history.prepare_append(row, 1.0)?.commit();
    }
    Ok(history)
}

/// The inverse of [[9/4, -9], [-9, 41]] times the residual scale
/// 45/2^20 gives variance (164 + 72t + 9t²)/2^20. The phase cancels
/// at +4 s, where omitting the covariance gives 308 instead of 596.
/// # Errors
/// Propagate construction, projection and clock-unit refusals.
/// # Panics
/// Require both the separate correction and the original fitted-mean error.
fn check_projected_covariance() -> TestResult {
    const U: i128 = DENOMINATOR / 1024;
    let line: time_core::ConditionedHistory = weighted_projection_history(&[-U, -9 * U, 4 * U])?;
    for (seconds, expected) in [
        (
            0_u64,
            fact(
                0x3f89_9ccc_999f_ff00,
                0x3f89_9ccc_999f_ff00,
                0x3f89_9ccc_999f_ff01,
                0x3c16_6234_063b_88ef,
            ),
        ),
        (
            1,
            fact(
                0x3f8f_4e11_5049_ec26,
                0x3f8f_4e11_5049_ec25,
                0x3f8f_4e11_5049_ec26,
                0x3c2b_6656_b6bd_5d76,
            ),
        ),
        (
            4,
            fact(
                0x3f98_69c1_a85c_c346,
                0x3f98_69c1_a85c_c346,
                0x3f98_69c1_a85c_c347,
                0x3c3f_cc99_de11_b1d2,
            ),
        ),
    ] {
        let at: MonotonicNs = MonotonicNs::new((5 + seconds) * 1_000_000_000);
        let view: ConditionedProjection<'_> =
            line.project(context(), at, horizon(seconds * 1_000_000_000)?)?;
        assert_scalar(phase_error(view.phase_standard_error()), expected);
        if seconds == 4 {
            assert_eq!(view.phase_correction_seconds().value().to_bits(), 0);
        }
    }
    Ok(())
}

/// For a = −1/128 and b = 3/512, two readings straddle the root 4/3.
/// The exact results are −1/512000000000 and 1/256000000000. Fused
/// points end in 0x0c40000000 and 0x0be0000000 respectively.
/// # Errors
/// Propagate any admission or calculation failure.
/// # Panics
/// Require separate binary64 rounding and canonical zero on exact cancellation.
#[test]
fn conditioned_projection_orders_rounding() -> TestResult {
    const U: i128 = DENOMINATOR / 1024;
    check_projected_covariance()?;
    let line: time_core::ConditionedHistory =
        projection_history(3_000_000_000, false, &[-24 * U, -21 * U, 0])?;
    for (at, expected) in [
        (
            4_333_333_333,
            fact(
                0xbd81_2e0c_0000_0000,
                0xbd81_2e0b_e826_d695,
                0xbd81_2e0b_e826_d694,
                0x3c07_d929_6b4d_19d3,
            ),
        ),
        (
            4_333_333_334,
            fact(
                0x3d91_2e0c_0000_0000,
                0x3d91_2e0b_e826_d694,
                0x3d91_2e0b_e826_d695,
                0x3c17_d929_6b4d_19d3,
            ),
        ),
    ] {
        let view: ConditionedProjection<'_> =
            line.project(context(), MonotonicNs::new(at), horizon(1_333_333_334)?)?;
        assert_scalar(phase(view.phase_correction_seconds()), expected);
    }
    let cancel: time_core::ConditionedHistory =
        projection_history(3_000_000_000, false, &[15 * U, 12 * U, 0])?;
    let zero: ConditionedProjection<'_> = cancel.project(
        context(),
        MonotonicNs::new(4_000_000_000),
        horizon(1_000_000_000)?,
    )?;
    assert_scalar(phase(zero.phase_correction_seconds()), fact(0, 0, 0, 0));
    Ok(())
}

/// Observe the positive-elapsed statistic where the hidden geometry matters.
/// # Errors
/// Propagate a refused one-second evaluation.
fn one_second_error(history: &time_core::ConditionedHistory, at: u64) -> TestResult<[u64; 4]> {
    let view: ConditionedProjection<'_> =
        history.project(context(), MonotonicNs::new(at), horizon(1_000_000_000)?)?;
    Ok(phase_error(view.phase_standard_error()).map(f64::to_bits))
}

/// Read the committed pulse through a failed replacement at a later instant.
/// # Errors
/// Propagate a missing or unexpected outcome or clock-unit error.
/// # Panics
/// Require the original arithmetic bounds and the exact refusal causes.
fn check_refused_projection(
    history: &mut time_core::ConditionedHistory,
    incoming: ExactObservationRow,
    later: MonotonicNs,
) -> TestResult<[u64; 4]> {
    let advanced: ConditionedProjection<'_> =
        history.project(context(), later, horizon(1_000_000_000)?)?;
    assert_eq!(advanced.elapsed().numerator_magnitude(), 2_000_000_000);
    assert_eq!(format!("{advanced:?}"), "ConditionedProjection { .. }");
    let initial: [u64; 4] = phase_error(advanced.phase_standard_error()).map(f64::to_bits);
    // Original pulse gives variance 14/9 at +1 s.
    assert!(initial[1] <= 0x3ff3_f49c_0b9a_d4db);
    assert!(initial[2] >= 0x3ff3_f49c_0b9a_d4dc);
    assert_eq!(initial[0], 0x3ff3_f49c_0b9a_d4dc);
    assert_eq!(
        history.prepare_append(incoming, 0.0).err(),
        Some(time_core::ConditionedHistoryError::Window(
            ConditionedWindowError::InvalidPrecision
        ))
    );
    assert_eq!(one_second_error(history, 3_000_000_000)?, initial);
    assert_eq!(
        history
            .project(context(), later, horizon(0)?)
            .err()
            .ok_or("expected projection refusal")?,
        ConditionedProjectionError::BeyondHorizon
    );
    Ok(initial)
}

/// Exercise each declaration before warmup, then warmup, refusal, cancellation
/// and replacement through the committed owner.
/// # Errors
/// Propagate a failed observation, projection, label or missing report.
/// # Panics
/// Require the original decision population after refusal and the replacement
/// only after its real commit. No read may refresh the extrapolation interval.
#[test]
fn conditioned_projection_guards_committed_state() -> TestResult {
    let mut history: time_core::ConditionedHistory =
        time_core::ConditionedHistory::new(context(), 3)?;
    let input: Vec<ExactObservationRow> =
        seconds_rows(&[0, 1, 2, 3], &[0, DENOMINATOR, 0, 17], &[1.0; 4])?;
    let at: MonotonicNs = MonotonicNs::new(2_000_000_000);
    let limit: MonotonicDurationNs = horizon(0)?;
    let mut other: [DeclaredObservationContext; 6] = [context(); 6];
    for (i, label) in other.iter_mut().enumerate() {
        let mut tags: [NonZeroU64; 6] = [NonZeroU64::MIN; 6];
        tags[i] = NonZeroU64::MAX;
        let [source, config, association, clock, mapping, path]: [NonZeroU64; 6] = tags;
        *label = DeclaredObservationContext::new(source, config, association, clock, mapping, path);
        assert_eq!(
            history
                .project(*label, at, limit)
                .err()
                .ok_or("expected projection refusal")?,
            ConditionedProjectionError::ContextMismatch
        );
    }
    for row in &input[..3] {
        assert_eq!(
            history
                .project(context(), at, limit)
                .err()
                .ok_or("expected projection refusal")?,
            ConditionedProjectionError::NoFit
        );
        history.prepare_append(*row, 1.0)?.commit();
    }
    let saved: Vec<RowSnapshot> = snapshot(history.decision_rows());
    let original: [u64; 4] = phase(
        history
            .report()
            .ok_or("missing fit")?
            .phase_correction_seconds(),
    )
    .map(f64::to_bits);
    assert_ne!(original[0], 0);
    for label in other {
        assert_eq!(
            history
                .project(label, at, limit)
                .err()
                .ok_or("expected projection refusal")?,
            ConditionedProjectionError::ContextMismatch
        );
    }
    let later: MonotonicNs = MonotonicNs::new(3_000_000_000);
    let initial: [u64; 4] = check_refused_projection(&mut history, input[3], later)?;
    {
        let pending: time_core::PreparedConditionedAppend<'_> =
            history.prepare_append(input[3], 0.5)?;
        assert_eq!(pending.input_rows().len(), 4);
    }
    let prior: ConditionedProjection<'_> = history.project(context(), at, limit)?;
    assert_eq!(prior.elapsed().numerator_magnitude(), 0);
    assert_eq!(
        phase_error(prior.phase_standard_error()).map(f64::to_bits),
        phase_error(prior.report().phase_standard_error()).map(f64::to_bits)
    );
    assert_eq!(one_second_error(&history, 3_000_000_000)?, initial);
    assert_eq!(
        phase(prior.phase_correction_seconds()).map(f64::to_bits),
        original
    );
    assert_eq!(snapshot(history.decision_rows()), saved);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(1.0_f64.to_bits())
    );
    history.prepare_append(input[3], 0.5)?.commit();
    assert_eq!(
        history
            .project(context(), at, limit)
            .err()
            .ok_or("expected projection refusal")?,
        ConditionedProjectionError::BeforeAnchor
    );
    let current: ConditionedProjection<'_> = history.project(context(), later, limit)?;
    assert_eq!(current.newest_row().corrected_phase_numerator(), 17);
    assert_eq!(current.newest_row().observation_key().get(), 4);
    assert_eq!(current.elapsed().numerator_magnitude(), 0);
    // Four unit weights, residual variance near 7/20 and leverage 3/2.
    // Use all 17 numerator units in the exact target.
    let replacement: [u64; 4] = one_second_error(&history, 4_000_000_000)?;
    assert_eq!(replacement[0], 0x3fe7_2faa_fc7e_3cd6);
    assert!(replacement[1] <= 0x3fe7_2faa_fc7e_3cd6);
    assert!(replacement[2] >= 0x3fe7_2faa_fc7e_3cd7);
    Ok(())
}

/// One nanosecond chart and one signed-lattice quantum for the C42 controls.
const SECOND_NS: u64 = 1_000_000_000;
/// An exact power of two in seconds.
const Q33_SECOND: f64 = 1.0 / 8_589_934_592.0;

/// C27 prunes four contributors from the decision history at append twelve.
/// Their influence ends only after another search with different inputs.
/// # Errors
/// Propagate failure to build any fixture or reach a required healthy case.
/// # Panics
/// Require the independently indexed decision, fitted and timing populations.
#[test]
fn conditioned_receipts_survive_pruning() -> TestResult {
    let input: Vec<ExactObservationRow> =
        append_trajectory(&[0, 0, 35, 49, 42, 43, 25, 16, 9, 4, 1, 0, 0])?;
    check_delay_population(&input)?;
    check_delay_eviction()?;
    check_delayed_pruning(&input)?;
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let at: MonotonicNs = MonotonicNs::new(12 * SECOND_NS);
    let later: MonotonicNs = MonotonicNs::new(12 * SECOND_NS + 1);
    let end: MonotonicNs = MonotonicNs::new(20 * SECOND_NS);
    let limit: MonotonicDurationNs = horizon(2 * SECOND_NS)?;
    for (index, &row) in input[..12].iter().enumerate() {
        let receive: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
        source.append(
            row,
            0.25,
            receive,
            if index == 0 { at } else { end },
            receive,
            terms,
        )?;
    }
    assert_eq!(
        snapshot(source.history().decision_rows()),
        snapshot(&input[4..12])
    );
    assert_eq!(
        snapshot(source.history().original_rows()),
        snapshot(&input[8..12])
    );
    let first: FixtureConditionedView<'_> = source.project_latest(&input[11], at, limit)?;
    assert_eq!(first.contributors().len(), 12);
    for (index, stamp) in first.contributors().iter().enumerate() {
        assert_eq!(stamp.key().get(), u64::try_from(index)? + 1);
        assert_eq!(
            stamp.received_at().nanoseconds(),
            u64::try_from(index)? * SECOND_NS
        );
        assert_eq!(stamp.valid_through(), if index == 0 { at } else { end });
    }
    assert_eq!(
        source.project_latest(&input[11], later, limit).err(),
        Some(FixtureConditionedError::Expired)
    );
    // The numerical owner permits reusing a key outside its retained suffix.
    let reused: ExactObservationRow =
        ExactObservationRow::new(context(), NonZeroU64::MIN, 12 * SECOND_NS, false, 0, 1.0)?;
    source.append(reused, 0.25, at, end, at, terms)?;
    assert_eq!(
        source.project_latest(&input[0], later, limit).err(),
        Some(FixtureConditionedError::Anchor)
    );
    let next: FixtureConditionedView<'_> = source.project_latest(&reused, later, limit)?;
    assert_eq!(
        next.contributors()
            .iter()
            .map(|item| item.key().get())
            .collect::<Vec<_>>(),
        [5, 6, 7, 8, 9, 10, 11, 12, 1]
    );
    assert_eq!(next.contributors()[8].received_at(), at);
    assert_eq!(next.contributors()[8].valid_through(), end);
    check_timed_capacity()
}

/// Exercise the public delay operands without the enclosing Core fit.
/// # Errors
/// Fail on refusal of a valid half-delay or multiplier.
/// # Panics
/// Reject any invalid operand before it can hide in a minimum.
#[test]
fn conditioned_peer_delay_checks_every_operand() -> TestResult {
    use FixtureConditionedError::{InvalidDelayRatio, InvalidPeerDelay};
    use time_core::{FixtureDelayRatio, FixturePeerHalfDelay};

    let smallest: f64 = f64::MIN_POSITIVE;
    let _valid: FixturePeerHalfDelay = FixturePeerHalfDelay::new(smallest, smallest)?;
    for invalid in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1.0,
        -0.0,
        0.0,
        smallest.next_down(),
    ] {
        assert_eq!(
            FixturePeerHalfDelay::new(invalid, 1.0).err(),
            Some(InvalidPeerDelay)
        );
        assert_eq!(
            FixturePeerHalfDelay::new(0.25, invalid).err(),
            Some(InvalidPeerDelay)
        );
        assert_eq!(
            FixtureDelayRatio::new(invalid).err(),
            Some(InvalidDelayRatio)
        );
    }
    assert_eq!(
        FixturePeerHalfDelay::new(0.25, 0.25_f64.next_down()).err(),
        Some(InvalidPeerDelay)
    );
    assert_eq!(
        FixtureDelayRatio::new(1.0_f64.next_down()).err(),
        Some(InvalidDelayRatio)
    );
    assert!(FixtureDelayRatio::new(1.0).is_ok());
    Ok(())
}

/// Six prior half-delays are independent of the arriving one and its distance.
/// # Errors
/// Preserve any unexpected public constructor or arithmetic refusal.
/// # Panics
/// Refuse a minimum computed without any one prior or an invalid product.
#[test]
fn conditioned_peer_delay_checks_six_prior_values() -> TestResult {
    use FixtureConditionedError::{DelayArithmetic, ExcessDelay};
    use time_core::{FixtureDelayRatio, FixturePeerHalfDelay};

    let ratio: FixtureDelayRatio = FixtureDelayRatio::new(1.125)?;
    let limit: f64 = 0.28125;
    for index in 0..6 {
        let mut previous: [FixturePeerHalfDelay; 6] = [FixturePeerHalfDelay::new(0.375, 0.5)?; 6];
        previous[index] = FixturePeerHalfDelay::new(0.25, 1.0)?;
        for incoming in [limit.next_down(), limit] {
            ratio.check_six(&previous, FixturePeerHalfDelay::new(incoming, 0.5)?)?;
        }
        assert_eq!(
            ratio.check_six(&previous, FixturePeerHalfDelay::new(limit.next_up(), 0.5)?),
            Err(ExcessDelay)
        );
    }
    let large: FixturePeerHalfDelay = FixturePeerHalfDelay::new(2.0, 2.0)?;
    // Including the smaller arrival in the minimum would mask overflow.
    let small: FixturePeerHalfDelay = FixturePeerHalfDelay::new(0.25, 0.5)?;
    let last: f64 = f64::MAX / 2.0;
    FixtureDelayRatio::new(last)?.check_six(&[large; 6], small)?;
    assert_eq!(
        FixtureDelayRatio::new(last.next_up())?.check_six(&[large; 6], small),
        Err(DelayArithmetic(ConditionedFitIssue::NonFinite))
    );
    Ok(())
}

/// Hold dispersion and growth fixed while varying the original peer half-delay.
/// # Errors
/// Preserve malformed projection terms at their constructor.
fn delay_terms(half: f64) -> TestResult<FixtureProjectionTerms> {
    Ok(FixtureProjectionTerms::new(half, 0.0, 0.0)?)
}

/// Exercise the six-current trigger and the independent minimum over all
/// carried inputs. Key three is auxiliary at the first real comparison.
/// # Errors
/// Propagate setup, fit, restart or projection failures.
/// # Panics
/// Require the exact populations, half-delays, cutoffs and publication effects.
fn check_delay_population(input: &[ExactObservationRow]) -> TestResult {
    use FixtureConditionedError::{Chronology, ExcessDelay, RestartUnavailable};
    let mut source: FixtureConditionedSource =
        FixtureConditionedSource::with_delay_ratio(context(), 3, 2.0)?;
    let common: MonotonicNs = MonotonicNs::new(12 * SECOND_NS);
    let last: MonotonicNs = MonotonicNs::new(20 * SECOND_NS);
    let restart: MonotonicNs = MonotonicNs::new(20 * SECOND_NS + 1);
    let spike: FixtureProjectionTerms = delay_terms(5.0 / 16.0)?;
    for (index, &row) in input[..12].iter().enumerate() {
        let at: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
        let cutoff: MonotonicNs = if index == 2 { last } else { common };
        let terms: FixtureProjectionTerms = match index {
            2 => delay_terms(0.125)?,
            9 => {
                assert_eq!(source.history().sample_count(), 5);
                assert_eq!(source.history().retained_prefix(), 4);
                spike
            }
            10 => {
                assert_eq!(source.history().sample_count(), 6);
                let before: Vec<RowSnapshot> = snapshot(source.history().decision_rows());
                let prior: &time_core::ConditionedHistoryReport =
                    source.history().report().ok_or("six fitted rows")?;
                let values: [[u64; 4]; 5] = report_enclosures(prior);
                let counts: [usize; 8] = report_counts(prior);
                assert_eq!(
                    source.prepare_append(row, 0.5, at, cutoff, at, spike).err(),
                    Some(ExcessDelay)
                );
                assert_eq!(snapshot(source.history().decision_rows()), before);
                assert_eq!(source.history().current_precision_seconds(), Some(0.25));
                let unchanged: FixtureConditionedView<'_> =
                    source.project_latest(&input[9], at, horizon(SECOND_NS)?)?;
                assert_eq!(unchanged.admitted_at().nanoseconds(), 9 * SECOND_NS);
                assert_eq!(unchanged.terms(), spike);
                assert_eq!(report_counts(unchanged.fit().report()), counts);
                assert_eq!(report_enclosures(unchanged.fit().report()), values);
                delay_terms(0.25)?
            }
            _ => delay_terms(3.0 / 16.0)?,
        };
        source.append(row, 0.25, at, cutoff, at, terms)?;
    }
    assert_eq!(
        snapshot(source.history().decision_rows()),
        snapshot(&input[4..12])
    );
    assert_eq!(
        snapshot(source.history().original_rows()),
        snapshot(&input[8..12])
    );
    assert_eq!(
        source.restart_after_expiry(MonotonicNs::new(0)),
        Err(Chronology)
    );
    for tick in [common.nanoseconds() + 1, last.nanoseconds()] {
        assert_eq!(
            source.restart_after_expiry(MonotonicNs::new(tick)),
            Err(RestartUnavailable)
        );
    }
    let view: FixtureConditionedView<'_> =
        source.project_latest(&input[11], common, horizon(SECOND_NS)?)?;
    assert_eq!(view.contributors().len(), 12);
    for (index, stamp) in view.contributors().iter().enumerate() {
        assert_eq!(stamp.key(), input[index].observation_key());
        assert_eq!(
            stamp.received_at().nanoseconds(),
            input[index].reference_whole_ns()
        );
        assert_eq!(
            stamp.valid_through(),
            if index == 2 { last } else { common }
        );
        let half: f64 = match index {
            2 => 0.125,
            9 => 5.0 / 16.0,
            10 => 0.25,
            _ => 3.0 / 16.0,
        };
        assert_eq!(stamp.half_delay_seconds().to_bits(), half.to_bits());
    }
    source.restart_after_expiry(restart)?;
    assert_eq!(source.history().context(), context());
    assert_eq!(source.history().configured_minimum(), 3);
    assert!(source.history().current_precision_seconds().is_none());
    assert!(source.history().decision_rows().is_empty());
    assert!(source.history().report().is_none());
    assert_eq!(
        source.restart_after_expiry(restart),
        Err(RestartUnavailable)
    );
    let early: ExactObservationRow =
        ExactObservationRow::new(context(), NonZeroU64::MIN, last.nanoseconds(), true, 0, 1.0)?;
    assert_eq!(
        source.append(early, 1.0, restart, restart, restart, spike),
        Err(Chronology)
    );
    check_relearned_delay(&mut source, context(), restart)
}

/// Rewarm at the exact start using a higher delay. Both resets keep the ratio.
/// # Errors
/// Preserve fresh row, time, admission and projection failures.
/// # Panics
/// Reject any old contribution, premature fit or lost relative limit.
fn check_relearned_delay(
    source: &mut FixtureConditionedSource,
    chart: DeclaredObservationContext,
    start: MonotonicNs,
) -> TestResult {
    let end: MonotonicNs = MonotonicNs::new(start.nanoseconds() + 7 * SECOND_NS);
    for index in 0..7 {
        let tick: u64 = start.nanoseconds() + index * SECOND_NS;
        let at: MonotonicNs = MonotonicNs::new(tick);
        let key: NonZeroU64 = NonZeroU64::new(20 + index).ok_or("fresh key")?;
        let row: ExactObservationRow = ExactObservationRow::new(chart, key, tick, false, 0, 1.0)?;
        let half: f64 = if index == 6 {
            assert_eq!(
                source.append(row, 1.0, at, end, at, delay_terms(0.625_f64.next_up())?),
                Err(FixtureConditionedError::ExcessDelay)
            );
            0.625
        } else {
            5.0 / 16.0
        };
        source.append(row, 1.0, at, end, at, delay_terms(half)?)?;
        assert_eq!(source.history().sample_count(), usize::try_from(index)? + 1);
        assert_eq!(source.history().report().is_some(), index >= 2);
        if (2..6).contains(&index) {
            let view: FixtureConditionedView<'_> = source.project_latest(&row, at, horizon(0)?)?;
            assert_eq!(view.interval().lower(), -2_684_354_560);
            assert_eq!(view.interval().upper(), 2_684_354_560);
        }
    }
    Ok(())
}

/// Distinguish removal of precisely one capacity victim from skipping a live minimum.
/// # Errors
/// Preserve the first setup, legal admission or projection failure.
/// # Panics
/// Require correct incoming decision, stamp alignment and original prior state.
fn check_delay_eviction() -> TestResult {
    let input: Vec<ExactObservationRow> = append_trajectory(&[0; 65])?;
    let end: MonotonicNs = MonotonicNs::new(65 * SECOND_NS);
    for minimum in [0, 1] {
        let mut source: FixtureConditionedSource =
            FixtureConditionedSource::with_delay_ratio(context(), 3, 2.0)?;
        for (index, &row) in input[..64].iter().enumerate() {
            let at: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
            if index == 63 {
                assert_eq!(
                    source.append(row, 0.25, at, end, at, delay_terms(5.0 / 16.0)?),
                    Err(FixtureConditionedError::ExcessDelay)
                );
            }
            let half: f64 = if index == minimum { 0.125 } else { 3.0 / 16.0 };
            source.append(row, 0.25, at, end, at, delay_terms(half)?)?;
        }
        let at: MonotonicNs = MonotonicNs::new(64 * SECOND_NS);
        let result: Result<(), FixtureConditionedError> =
            source.append(input[64], 0.25, at, end, at, delay_terms(5.0 / 16.0)?);
        let offset: usize = if minimum == 0 {
            result?;
            1
        } else {
            assert_eq!(result, Err(FixtureConditionedError::ExcessDelay));
            0
        };
        let expected: &[ExactObservationRow] = &input[offset..offset + 64];
        assert_eq!(
            snapshot(source.history().decision_rows()),
            snapshot(expected)
        );
        let view: FixtureConditionedView<'_> =
            source.project_latest(&expected[63], at, horizon(SECOND_NS)?)?;
        assert_eq!(view.contributors().len(), 64);
        for (stamp, row) in view.contributors().iter().zip(expected) {
            assert_eq!(stamp.key(), row.observation_key());
        }
    }
    Ok(())
}

/// Observe the original C27 stamps independently of the retained numerical suffix.
/// Only key three expires at twelve seconds. All other cutoffs are distinct.
/// # Errors
/// Propagate an unrepresentable fixture index.
/// # Panics
/// Fail on any crossed identity, time or count.
fn check_paired_stamps(stamps: &[time_core::FixtureContributor], count: usize) -> TestResult {
    assert_eq!(stamps.len(), count);
    for (index, stamp) in stamps.iter().enumerate() {
        let second: u64 = u64::try_from(index)?;
        let end: u64 = if index == 2 { 12 } else { 20 + second };
        assert_eq!(stamp.key().get(), second + 1);
        assert_eq!(stamp.received_at().nanoseconds(), second * SECOND_NS);
        assert_eq!(stamp.valid_through().nanoseconds(), end * SECOND_NS);
    }
    Ok(())
}

/// C27 row twelve uses the first four rows before pruning them. A single
/// interior expiry can therefore prevent publication of an otherwise fresh fit.
/// # Errors
/// Preserve unexpected preparation, publication or inspection failures.
/// # Panics
/// Check both halves of the previous update after every refusal, then the
/// selected rows, unchanged cutoffs and actual admission instant on success.
fn check_delayed_pruning(input: &[ExactObservationRow]) -> TestResult {
    use FixtureConditionedError::{Chronology, Expired, PrecisionChanged};
    let previous: FixtureProjectionTerms = FixtureProjectionTerms::new(0.125, 0.25, 0.0625)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    assert!(source.committed_timing().is_none());
    let cutoff: MonotonicNs = MonotonicNs::new(12 * SECOND_NS);
    let receive: MonotonicNs = MonotonicNs::new(11 * SECOND_NS);
    let start: MonotonicNs = MonotonicNs::new(11 * SECOND_NS + 1);
    let end: MonotonicNs = MonotonicNs::new(31 * SECOND_NS);
    let late: MonotonicNs = MonotonicNs::new(12 * SECOND_NS + 1);
    let limit: MonotonicDurationNs = horizon(3 * SECOND_NS)?;
    for (index, &row) in input[..11].iter().enumerate() {
        let at: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
        let through: MonotonicNs = if index == 2 {
            cutoff
        } else {
            MonotonicNs::new(at.nanoseconds() + 20 * SECOND_NS)
        };
        source.append(row, 0.5, at, through, at, previous)?;
    }
    let original: [[u64; 4]; 5] =
        report_enclosures(source.history().report().ok_or("missing prior fit")?);
    for outcome in [
        None,
        Some((receive, 0.25, Chronology)),
        Some((start, 0.25_f64.next_up(), PrecisionChanged)),
        Some((cutoff, 0.5, PrecisionChanged)),
        Some((cutoff, f64::NAN, PrecisionChanged)),
        Some((late, 0.25, Expired)),
        Some((late, 0.5, Expired)),
    ] {
        {
            let pending: time_core::PreparedFixtureConditionedAppend<'_> =
                source.prepare_append(input[11], 0.25, receive, end, start, terms)?;
            assert_eq!(snapshot(pending.input_rows()), snapshot(&input[..12]));
            check_paired_stamps(pending.contributors(), 12)?;
            assert_eq!(
                format!("{pending:?}"),
                "PreparedFixtureConditionedAppend { .. }"
            );
            if let Some((at, precision, cause)) = outcome {
                assert_eq!(pending.commit_at(at, precision), Err(cause));
                assert!(cause.source().is_none());
            }
        }
        check_prior_publication(&source, input, original, cutoff, late, limit)?;
    }
    source
        .prepare_append(input[11], 0.25, receive, end, start, terms)?
        .commit_at(cutoff, 0.25)?;
    check_publication_floor(&mut source, input, cutoff, end, late, limit, terms)
}

/// Verify the prior complete fit and lifetime after one cancelled or refused proposal.
/// # Errors
/// Propagate an unexpected projection or malformed time record.
/// # Panics
/// Detect a premature update to any of the paired populations or terms.
fn check_prior_publication(
    source: &FixtureConditionedSource,
    input: &[ExactObservationRow],
    original: [[u64; 4]; 5],
    cutoff: MonotonicNs,
    late: MonotonicNs,
    limit: MonotonicDurationNs,
) -> TestResult {
    use FixtureConditionedError::Expired;
    // Inspect the prior fit as of its original validity interval.
    let history: &time_core::ConditionedHistory = source.history();
    assert_eq!(history.configured_minimum(), 3);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(0.5_f64.to_bits())
    );
    assert_eq!(snapshot(history.decision_rows()), snapshot(&input[..11]));
    assert_eq!(snapshot(history.original_rows()), snapshot(&input[4..11]));
    let old: FixtureConditionedView<'_> = source.project_latest(&input[10], cutoff, limit)?;
    assert_eq!(old.admitted_at().nanoseconds(), 10 * SECOND_NS);
    assert_eq!(
        old.terms().half_delay_seconds().to_bits(),
        0.125_f64.to_bits()
    );
    assert_eq!(
        old.terms().dispersion_seconds().to_bits(),
        0.25_f64.to_bits()
    );
    assert_eq!(
        old.terms().skew_seconds_per_second().to_bits(),
        0.0625_f64.to_bits()
    );
    check_paired_stamps(old.contributors(), 11)?;
    let report: &time_core::ConditionedHistoryReport = old.fit().report();
    assert_eq!(report_enclosures(report), original);
    assert_eq!(report_counts(report), [4, 3, 0, 11, 4, 4, 3, 5]);
    assert_eq!(report.stop(), ConditionedSelectionStop::RunsPassed);
    assert_eq!(
        source.project_latest(&input[10], late, limit).err(),
        Some(Expired)
    );
    let (admitted, contributors, terms): (
        MonotonicNs,
        &[time_core::FixtureContributor],
        FixtureProjectionTerms,
    ) = source
        .committed_timing()
        .ok_or("missing committed timing")?;
    assert_eq!(admitted.nanoseconds(), 10 * SECOND_NS);
    check_paired_stamps(contributors, 11)?;
    assert_eq!(terms.half_delay_seconds().to_bits(), 0.125_f64.to_bits());
    assert_eq!(terms.dispersion_seconds().to_bits(), 0.25_f64.to_bits());
    assert_eq!(
        terms.skew_seconds_per_second().to_bits(),
        0.0625_f64.to_bits()
    );
    Ok(())
}

/// Observe the successful delayed admission through each following operation.
/// # Errors
/// Propagate unexpected refusal of the new projection or the next valid row.
/// # Panics
/// Require the actual final instant to govern projection, append and path change.
fn check_publication_floor(
    source: &mut FixtureConditionedSource,
    input: &[ExactObservationRow],
    cutoff: MonotonicNs,
    end: MonotonicNs,
    late: MonotonicNs,
    limit: MonotonicDurationNs,
    terms: FixtureProjectionTerms,
) -> TestResult {
    use FixtureConditionedError::{Chronology, Expired};
    let before: MonotonicNs = MonotonicNs::new(12 * SECOND_NS - 1);
    assert_eq!(
        source.project_latest(&input[11], before, limit).err(),
        Some(Chronology)
    );
    let one: NonZeroU64 = NonZeroU64::MIN;
    let next: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, one, one, one, NonZeroU64::new(2).ok_or("path")?);
    assert_eq!(source.reacquire_path(next, before), Err(Chronology));
    let later: ExactObservationRow = ExactObservationRow::new(
        context(),
        input[12].observation_key(),
        11_500_000_000,
        false,
        0,
        1.0,
    )?;
    assert_eq!(
        source.append(later, 0.25, before, end, before, terms),
        Err(Chronology)
    );
    let current: FixtureConditionedView<'_> = source.project_latest(&input[11], cutoff, limit)?;
    assert_eq!(current.admitted_at(), cutoff);
    assert_eq!(current.terms().half_delay_seconds().to_bits(), 0);
    assert_eq!(current.terms().dispersion_seconds().to_bits(), 0);
    assert_eq!(current.terms().skew_seconds_per_second().to_bits(), 0);
    check_paired_stamps(current.contributors(), 12)?;
    let (admitted, contributors, stored_terms): (
        MonotonicNs,
        &[time_core::FixtureContributor],
        FixtureProjectionTerms,
    ) = source
        .committed_timing()
        .ok_or("missing committed timing")?;
    assert_eq!(admitted, cutoff);
    check_paired_stamps(contributors, 12)?;
    assert_eq!(stored_terms.half_delay_seconds().to_bits(), 0);
    assert_eq!(stored_terms.dispersion_seconds().to_bits(), 0);
    assert_eq!(stored_terms.skew_seconds_per_second().to_bits(), 0);
    assert_eq!(
        snapshot(source.history().decision_rows()),
        snapshot(&input[4..12])
    );
    assert_eq!(
        snapshot(source.history().original_rows()),
        snapshot(&input[8..12])
    );
    assert_eq!(
        source
            .history()
            .current_precision_seconds()
            .map(f64::to_bits),
        Some(0.25_f64.to_bits())
    );
    assert_eq!(
        report_counts(current.fit().report()),
        [8, 3, 4, 8, 3, 3, 2, 2]
    );
    assert_eq!(
        current.fit().report().stop(),
        ConditionedSelectionStop::RunsPassed
    );
    assert_eq!(
        source.project_latest(&input[11], late, limit).err(),
        Some(Expired)
    );
    // The next search no longer uses key three. Its old lifetime cannot block
    // the new receipt sharing the retired key, even after the original cutoff.
    let reused: ExactObservationRow = ExactObservationRow::new(
        context(),
        input[2].observation_key(),
        12 * SECOND_NS,
        false,
        0,
        1.0,
    )?;
    source
        .prepare_append(reused, 0.25, cutoff, end, late, terms)?
        .commit_at(late, 0.25)?;
    let fresh: FixtureConditionedView<'_> = source.project_latest(&reused, late, limit)?;
    assert_eq!(fresh.contributors().len(), 9);
    assert_eq!(fresh.contributors()[0].key().get(), 5);
    assert_eq!(fresh.contributors()[8].key().get(), 3);
    assert_eq!(fresh.contributors()[8].received_at(), cutoff);
    assert_eq!(fresh.contributors()[8].valid_through(), end);
    Ok(())
}

/// At capacity the evicted row does not contribute to the next search.
/// # Errors
/// Propagate failed admission, projection or conversion.
/// # Panics
/// Require an expired victim to be excluded only after actual eviction.
fn check_timed_capacity() -> TestResult {
    let input: Vec<ExactObservationRow> = append_trajectory(&[0; 65])?;
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    for (index, &row) in input.iter().enumerate() {
        let receive: MonotonicNs = MonotonicNs::new(u64::try_from(index)? * SECOND_NS);
        let through: MonotonicNs = MonotonicNs::new(if index == 0 {
            63 * SECOND_NS
        } else {
            65 * SECOND_NS
        });
        source.append(row, 1.0, receive, through, receive, terms)?;
    }
    let last: FixtureConditionedView<'_> = source.project_latest(
        &input[64],
        MonotonicNs::new(64 * SECOND_NS),
        horizon(SECOND_NS)?,
    )?;
    assert_eq!(last.contributors().len(), 64);
    assert_eq!(last.contributors()[0].key().get(), 2);
    assert_eq!(last.contributors()[63].key().get(), 65);
    // A separate owner loses key one between preparation and admission.
    let mut delayed: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    let start: MonotonicNs = MonotonicNs::new(64 * SECOND_NS);
    let final_at: MonotonicNs = MonotonicNs::new(64 * SECOND_NS + 1);
    let end: MonotonicNs = MonotonicNs::new(65 * SECOND_NS);
    for (index, &row) in input[..64].iter().enumerate() {
        let at: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
        delayed.append(
            row,
            1.0,
            at,
            if index == 0 { start } else { end },
            at,
            terms,
        )?;
    }
    let pending: time_core::PreparedFixtureConditionedAppend<'_> =
        delayed.prepare_append(input[64], 1.0, start, end, start, terms)?;
    assert_eq!(snapshot(pending.input_rows()), snapshot(&input[1..]));
    assert_eq!(pending.contributors().len(), 64);
    for (stamp, row) in pending.contributors().iter().zip(&input[1..]) {
        assert_eq!(stamp.key(), row.observation_key());
        assert_eq!(stamp.received_at().nanoseconds(), row.reference_whole_ns());
        assert_eq!(stamp.valid_through(), end);
    }
    pending.commit_at(final_at, 1.0)?;
    let view: FixtureConditionedView<'_> =
        delayed.project_latest(&input[64], final_at, horizon(1)?)?;
    assert_eq!(view.admitted_at(), final_at);
    assert_eq!(view.contributors().len(), 64);
    assert_eq!(view.contributors()[0].key().get(), 2);
    assert_eq!(view.contributors()[63].key().get(), 65);
    Ok(())
}

/// Require valid inputs from the first append and preserve the opt-in policy across a path change.
/// # Errors
/// Preserve construction, expiry and rewarming failures.
/// # Panics
/// Observe the prior population on refusal, and both neighbors of the last usable cutoff.
fn check_ratio_inputs() -> TestResult {
    use FixtureConditionedError::{InvalidDelayRatio, InvalidPeerDelay, UnboundedLifetime};
    for ratio in [
        f64::NEG_INFINITY,
        -0.0,
        1.0_f64.next_down(),
        f64::INFINITY,
        f64::NAN,
    ] {
        assert_eq!(
            FixtureConditionedSource::with_delay_ratio(context(), 3, ratio).err(),
            Some(InvalidDelayRatio)
        );
    }
    assert!(FixtureConditionedSource::with_delay_ratio(context(), 2, 1.0).is_err());
    let mut source: FixtureConditionedSource =
        FixtureConditionedSource::with_delay_ratio(context(), 4, 1.0)?;
    let origin: MonotonicNs = MonotonicNs::new(0);
    let last: MonotonicNs = MonotonicNs::new(u64::MAX);
    let end: MonotonicNs = MonotonicNs::new(u64::MAX - 1);
    let row: ExactObservationRow = append_trajectory(&[0])?[0];
    for half in [0.0, -0.0, 1.0_f64.next_up()] {
        assert_eq!(
            source.append(row, 0.25, origin, end, origin, delay_terms(half)?),
            Err(InvalidPeerDelay)
        );
    }
    assert_eq!(
        source.append(row, 0.25, origin, last, origin, delay_terms(1.0)?),
        Err(UnboundedLifetime)
    );
    assert!(source.history().decision_rows().is_empty());
    source.append(row, 0.25, origin, end, origin, delay_terms(1.0)?)?;
    source.restart_after_expiry(last)?;
    assert_eq!(source.history().configured_minimum(), 4);
    let one: NonZeroU64 = NonZeroU64::MIN;
    let path: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, one, one, one, NonZeroU64::new(2).ok_or("path")?);
    let mut other: FixtureConditionedSource =
        FixtureConditionedSource::with_delay_ratio(context(), 3, 2.0)?;
    other.append(row, 0.25, origin, end, origin, delay_terms(0.01)?)?;
    let at: MonotonicNs = MonotonicNs::new(SECOND_NS);
    other.reacquire_path(path, at)?;
    check_relearned_delay(&mut other, path, at)
}

/// Test one binary64 multiplication. The stored 0.1 times 1.5 is exactly
/// 10808639105689191 / 2^56, a tie rounding to the even upper neighbor.
/// # Errors
/// Propagate valid neighboring calculations or failed fixture setup.
/// # Panics
/// Reject an exchanged division, unordered cutoff or uncommitted low minimum.
fn check_ratio_math() -> TestResult {
    use FixtureConditionedError::{DelayArithmetic, ExcessDelay, PrecisionChanged};
    let one: f64 = 1.0;
    let half: f64 = f64::from_bits(0x3fb9_9999_9999_999a);
    let limit: f64 = f64::from_bits(0x3fc3_3333_3333_3334);
    let overflow: FixtureConditionedError = DelayArithmetic(ConditionedFitIssue::NonFinite);
    let large: f64 = f64::MAX / 2.0;
    let end: MonotonicNs = MonotonicNs::new(10 * SECOND_NS);
    let at: MonotonicNs = MonotonicNs::new(6 * SECOND_NS);
    for (peer, base, ratio, incoming, expected) in [
        (one, half, 1.5, limit.next_down(), Ok(())),
        (one, half, 1.5, limit, Ok(())),
        (one, half, 1.5, limit.next_up(), Err(ExcessDelay)),
        (one, 0.25, 1.25_f64.next_down(), 0.3125, Err(ExcessDelay)),
        (one, 0.25, 1.25, 0.3125, Ok(())),
        (one, 0.25, 1.25_f64.next_up(), 0.3125, Ok(())),
        (2.0, 2.0, large, 0.25, Ok(())),
        (2.0, 2.0, large.next_up(), 0.25, Err(overflow)),
    ] {
        let input: Vec<ExactObservationRow> =
            seconds_rows(&[0, 1, 2, 3, 4, 5, 6], &[0; 7], &[peer; 7])?;
        let mut source: FixtureConditionedSource =
            FixtureConditionedSource::with_delay_ratio(context(), 3, ratio)?;
        for &row in &input[..6] {
            let receive: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
            source.append(row, 0.25, receive, end, receive, delay_terms(base)?)?;
        }
        if expected.is_ok() {
            let low: FixtureProjectionTerms = delay_terms(base / 2.0)?;
            {
                let cancelled: time_core::PreparedFixtureConditionedAppend<'_> =
                    source.prepare_append(input[6], 0.25, at, end, at, low)?;
                assert_eq!(
                    cancelled.contributors()[6].half_delay_seconds().to_bits(),
                    (base / 2.0).to_bits()
                );
            }
            assert_eq!(
                source
                    .prepare_append(input[6], 0.25, at, end, at, low)?
                    .commit_at(at, 0.5),
                Err(PrecisionChanged)
            );
        }
        assert_eq!(
            source.append(input[6], 0.25, at, end, at, delay_terms(incoming)?),
            expected
        );
        let count: usize = if expected.is_ok() { 7 } else { 6 };
        assert_eq!(
            snapshot(source.history().decision_rows()),
            snapshot(&input[..count])
        );
        let current: FixtureConditionedView<'_> =
            source.project_latest(&input[count - 1], at, horizon(SECOND_NS)?)?;
        assert_eq!(current.contributors().len(), count);
        for stamp in &current.contributors()[..6] {
            assert_eq!(stamp.half_delay_seconds().to_bits(), base.to_bits());
        }
    }
    Ok(())
}

/// Refuse a late receipt after preparation, then retry on the original chart.
/// # Errors
/// Propagate construction, retry and legal inspection failures.
/// # Panics
/// Require unchanged owners and distinct timing, identity and projection causes.
#[test]
fn conditioned_receipts_preserve_failed_append() -> TestResult {
    use FixtureConditionedError::{Anchor, Chronology, Expired};
    check_ratio_inputs()?;
    check_ratio_math()?;
    check_path_reacquisition()?;
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let input: Vec<ExactObservationRow> = append_trajectory(&[0, 0, 0])?;
    let one: MonotonicNs = MonotonicNs::new(SECOND_NS);
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let late: MonotonicNs = MonotonicNs::new(3 * SECOND_NS + 1);
    let end: MonotonicNs = MonotonicNs::new(4 * SECOND_NS);
    let limit: MonotonicDurationNs = horizon(SECOND_NS)?;
    let third: ExactObservationRow = ExactObservationRow::new(
        context(),
        input[2].observation_key(),
        2 * SECOND_NS,
        true,
        0,
        1.0,
    )?;
    assert_eq!(source.project_latest(&third, at, limit).err(), Some(Anchor));
    source.append(input[0], 1.0, one, end, at, terms)?;
    let before: MonotonicNs = MonotonicNs::new(2 * SECOND_NS);
    assert_eq!(
        source.append(input[1], 1.0, one, end, before, terms),
        Err(Chronology)
    );
    source.append(input[1], 1.0, at, at, at, terms)?;
    assert_eq!(
        source.append(third, 1.0, before, end, at, terms),
        Err(Chronology)
    );
    assert_eq!(
        source.append(third, 1.0, late, end, at, terms),
        Err(Chronology)
    );
    assert_eq!(
        source.append(third, 0.25, at, end, late, terms),
        Err(Expired)
    );
    assert_eq!(
        snapshot(source.history().decision_rows()),
        snapshot(&input[..2])
    );
    assert_eq!(
        source
            .history()
            .current_precision_seconds()
            .map(f64::to_bits),
        Some(1.0_f64.to_bits())
    );
    assert!(source.history().report().is_none());
    source.append(third, 0.5, at, end, at, terms)?;
    let view: FixtureConditionedView<'_> = source.project_latest(&third, at, limit)?;
    assert_eq!(view.admitted_at(), at);
    assert_eq!(view.contributors().len(), 3);
    assert_eq!(view.contributors()[1].valid_through(), at);
    assert_eq!(
        source.project_latest(&third, before, limit).err(),
        Some(Chronology)
    );
    assert_eq!(
        source.project_latest(&third, late, limit).err(),
        Some(Expired)
    );
    assert!(matches!(
        source.project_latest(&third, at, horizon(SECOND_NS - 1)?),
        Err(FixtureConditionedError::Projection(_))
    ));
    for (key, half, phase, distance) in [
        (4, true, 0, 1.0),
        (3, false, 0, 1.0),
        (3, true, 1, 1.0),
        (3, true, 0, 2.0),
    ] {
        let other: ExactObservationRow = ExactObservationRow::new(
            context(),
            NonZeroU64::new(key).ok_or("zero key")?,
            2 * SECOND_NS,
            half,
            phase,
            distance,
        )?;
        assert_eq!(source.project_latest(&other, at, limit).err(), Some(Anchor));
    }
    let mut independent: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    assert_eq!(
        independent.append(third, 1.0, before, end, at, terms),
        Err(Chronology)
    );
    independent.append(input[0], 1.0, at, end, at, terms)?;
    assert_eq!(
        independent.append(input[1], 1.0, before, end, late, terms),
        Err(Chronology)
    );
    assert_eq!(source.history().original_rows().len(), 3);
    Ok(())
}

/// Only an explicit forward change retires a fit. A bad row cannot change paths.
/// # Errors
/// Propagate unexpected timing, label, history or projection failures.
/// # Panics
/// Require the same committed anchors before retirement and none immediately after.
fn check_path_reacquisition() -> TestResult {
    use FixtureConditionedError::{Anchor, Chronology, History, PathGeneration};
    let one: NonZeroU64 = NonZeroU64::MIN;
    let two: NonZeroU64 = NonZeroU64::new(2).ok_or("second path")?;
    let next: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, one, one, one, two);
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let (mut source, anchor): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(1, [1; 3], [0; 3], terms, false)?;
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let before: MonotonicNs = MonotonicNs::new(3 * SECOND_NS - 1);
    let limit: MonotonicDurationNs = horizon(0)?;
    let old: Vec<RowSnapshot> = snapshot(source.history().decision_rows());
    let changed: ExactObservationRow = ExactObservationRow::new(
        next,
        anchor.observation_key(),
        at.nanoseconds(),
        false,
        0,
        1.0,
    )?;
    assert_eq!(
        source.project_latest(&changed, at, limit).err(),
        Some(Anchor)
    );
    assert_eq!(
        source.append(changed, 0.5, at, at, at, terms),
        Err(History(time_core::ConditionedHistoryError::ContextMismatch))
    );
    assert_eq!(source.reacquire_path(next, before), Err(Chronology));
    assert_eq!(source.reacquire_path(context(), at), Err(PathGeneration));
    for index in 0..5 {
        let mut fields: [NonZeroU64; 5] = [one; 5];
        fields[index] = two;
        let [group, configuration, association, clock, mapping]: [NonZeroU64; 5] = fields;
        let foreign: DeclaredObservationContext =
            DeclaredObservationContext::new(group, configuration, association, clock, mapping, two);
        assert_eq!(source.reacquire_path(foreign, at), Err(PathGeneration));
        assert_eq!(snapshot(source.history().decision_rows()), old);
        assert_eq!(
            source
                .project_latest(&anchor, at, limit)?
                .contributors()
                .len(),
            3
        );
    }
    source.reacquire_path(next, at)?;
    assert_eq!(source.history().context(), next);
    assert!(source.history().decision_rows().is_empty());
    assert!(source.history().report().is_none());
    assert!(source.history().current_precision_seconds().is_none());
    assert_eq!(
        source.project_latest(&anchor, at, limit).err(),
        Some(Anchor)
    );
    assert_eq!(
        source.append(anchor, 1.0, at, at, at, terms),
        Err(History(time_core::ConditionedHistoryError::ContextMismatch))
    );
    let last: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, one, one, one, NonZeroU64::MAX);
    assert_eq!(source.reacquire_path(last, before), Err(Chronology));
    source.append(changed, 0.5, at, at, at, terms)?;
    assert_eq!(source.reacquire_path(context(), at), Err(PathGeneration));
    assert_eq!(source.reacquire_path(next, at), Err(PathGeneration));
    assert_eq!(source.history().sample_count(), 1);
    source.reacquire_path(last, at)?;
    assert_eq!(source.reacquire_path(last, at), Err(PathGeneration));
    assert_eq!(source.reacquire_path(context(), at), Err(PathGeneration));
    check_first_path_midpoint(next, terms)
}

/// Keep the cutover even without a successful row. An inclusive half-tick
/// comparison must precede any use of the later receive or admission time.
/// # Errors
/// Preserve unexpected append or projection failures.
/// # Panics
/// Check the original minimum, new population, distance and fresh cutoffs.
fn check_first_path_midpoint(
    next: DeclaredObservationContext,
    terms: FixtureProjectionTerms,
) -> TestResult {
    use FixtureConditionedError::{Chronology, Expired};
    let at: MonotonicNs = MonotonicNs::new(SECOND_NS);
    let end: MonotonicNs = MonotonicNs::new(5 * SECOND_NS);
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 4)?;
    source.reacquire_path(next, at)?;
    let early: ExactObservationRow =
        ExactObservationRow::new(next, NonZeroU64::MIN, SECOND_NS - 1, true, 0, 0.125)?;
    assert_eq!(
        source.append(early, 1.0, at, end, at, terms),
        Err(Chronology)
    );
    let mut accepted: Vec<ExactObservationRow> = Vec::new();
    for second in 1..=4 {
        let key: NonZeroU64 = NonZeroU64::new(second).ok_or("key")?;
        let tick: u64 = second * SECOND_NS;
        let received: MonotonicNs = MonotonicNs::new(tick);
        let row: ExactObservationRow = ExactObservationRow::new(next, key, tick, false, 0, 0.125)?;
        if second == 1 {
            let old: MonotonicNs = MonotonicNs::new(tick - 1);
            assert_eq!(
                source.append(row, 1.0, received, old, received, terms),
                Err(Expired)
            );
            assert!(source.history().decision_rows().is_empty());
        }
        source.append(row, 0.25, received, end, received, terms)?;
        accepted.push(row);
        assert_eq!(source.history().configured_minimum(), 4);
        assert_eq!(
            snapshot(source.history().decision_rows()),
            snapshot(&accepted)
        );
        assert_eq!(source.history().report().is_some(), second >= 3);
    }
    let fourth: &ExactObservationRow = accepted.last().ok_or("fourth row")?;
    let view: FixtureConditionedView<'_> =
        source.project_latest(fourth, end, horizon(SECOND_NS)?)?;
    assert_eq!(view.fit().report().minimum(), 4);
    assert_eq!(view.contributors().len(), 4);
    assert!(
        view.contributors()
            .iter()
            .all(|stamp: &time_core::FixtureContributor| stamp.valid_through() == end)
    );
    Ok(())
}

/// Build a three-observation source with its own association and optional
/// early middle cutoff. The newest observation is returned independently.
/// # Errors
/// Propagate invalid labels, inputs, timing and fit failures.
fn agreement_source(
    label: u64,
    generations: [u64; 3],
    phases: [i128; 3],
    terms: FixtureProjectionTerms,
    early: bool,
) -> TestResult<(FixtureConditionedSource, ExactObservationRow)> {
    spaced_source(label, generations, phases, terms, early, SECOND_NS, false)
}

/// Construct three ascending receives, optionally leading the last by half a ns
/// at its midpoint while retaining the original trailing receive for eligibility.
/// # Errors
/// Propagate invalid chart, timing or observation inputs.
fn spaced_source(
    label: u64,
    generations: [u64; 3],
    phases: [i128; 3],
    terms: FixtureProjectionTerms,
    early: bool,
    spacing_ns: u64,
    half_early: bool,
) -> TestResult<(FixtureConditionedSource, ExactObservationRow)> {
    let group: NonZeroU64 = NonZeroU64::new(label).ok_or("zero group")?;
    let chart: DeclaredObservationContext = DeclaredObservationContext::new(
        group,
        NonZeroU64::new(generations[0]).ok_or("zero configuration")?,
        group,
        NonZeroU64::new(generations[1]).ok_or("zero clock")?,
        NonZeroU64::new(generations[2]).ok_or("zero mapping")?,
        group,
    );
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(chart, 3)?;
    let mut newest: Option<ExactObservationRow> = None;
    for (index, phase) in phases.into_iter().enumerate() {
        let key: NonZeroU64 = NonZeroU64::new(u64::try_from(index)? + 1).ok_or("zero key")?;
        let at: MonotonicNs =
            MonotonicNs::new(key.get().checked_mul(spacing_ns).ok_or("fixture spacing")?);
        let half: bool = half_early && index == 2;
        let whole: u64 = at
            .nanoseconds()
            .checked_sub(u64::from(half))
            .ok_or("midpoint")?;
        let row: ExactObservationRow =
            ExactObservationRow::new(chart, key, whole, half, phase, 1.0)?;
        let end: MonotonicNs = MonotonicNs::new(if early && index == 1 {
            4 * SECOND_NS
        } else {
            6 * SECOND_NS
        });
        let current: FixtureProjectionTerms = if index == 2 {
            terms
        } else {
            FixtureProjectionTerms::new(9.0 * Q33_SECOND, 7.0 * Q33_SECOND, 11.0 * Q33_SECOND)?
        };
        source.append(row, 1.0, at, end, at, current)?;
        newest = Some(row);
    }
    Ok((source, newest.ok_or("missing newest")?))
}

/// Independent normal equations give rate 2d and fitted intercept d in
/// Q33 units. At age one the fitted correction is 3d and the raw drift
/// is 2d. The radial terms sum to six, with no statistical inflation.
/// # Errors
/// Propagate unexpected rejection or absence of the common witness.
/// # Panics
/// Require the raw component [6,9] instead of the fitted [5,10], for both signs.
#[test]
fn conditioned_agreement_uses_raw_anchor() -> TestResult {
    let at: MonotonicNs = MonotonicNs::new(4 * SECOND_NS);
    let later: MonotonicNs = MonotonicNs::new(4 * SECOND_NS + 1);
    let limit: MonotonicDurationNs = horizon(2 * SECOND_NS)?;
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
    let terms: FixtureProjectionTerms =
        FixtureProjectionTerms::new(Q33_SECOND, 2.0 * Q33_SECOND, 3.0 * Q33_SECOND)?;
    for base in [1_i64 << 53, -(1_i64 << 53)] {
        let mut inputs: Vec<(FixtureConditionedSource, ExactObservationRow)> = Vec::new();
        for (label, k, direction) in [(1, 0, 1), (2, 10, -1), (3, 14, -1), (4, 32, 1)] {
            let phases: [i128; 3] = [-4_i64, 1, 0].map(|value| {
                i128::from(base + k + direction * value) * 1_000_000_000 + 500_000_000
            });
            inputs.push(agreement_source(label, [1; 3], phases, terms, label == 3)?);
        }
        let views: Vec<FixtureConditionedView<'_>> = inputs
            .iter()
            .map(|(source, row)| source.project_latest(row, at, limit))
            .collect::<Result<_, _>>()?;
        let comparison: FixtureConditionedAgreement<'_, '_> =
            compare_conditioned(&views, at, quorum)?;
        assert_eq!(comparison.threshold().working(), 4);
        assert_eq!(comparison.threshold().required(), 3);
        assert_eq!(comparison.views().len(), 4);
        assert_eq!(
            comparison.guaranteed_overlap_q33(),
            Some((base + 7, base + 8))
        );
        for (view, (low, high, sign)) in comparison.views().iter().zip([
            (-4, 9, 1.0),
            (2, 15, -1.0),
            (6, 19, -1.0),
            (28, 41, 1.0),
        ]) {
            assert_eq!(view.interval().lower(), base + low);
            assert_eq!(view.interval().upper(), base + high);
            assert_eq!(
                view.terms().dispersion_seconds().to_bits(),
                (2.0 * Q33_SECOND).to_bits()
            );
            assert_eq!(
                view.fit().phase_correction_seconds().value().to_bits(),
                (3.0 * sign * Q33_SECOND).to_bits()
            );
        }
        check_anchor_supporters(&comparison, base)?;
        assert_eq!(
            compare_conditioned(&views, later, quorum).err(),
            Some(FixtureConditionedError::Chart)
        );
        // At two seconds the center is K + 4.5 and the radius is nine.
        let (first, original) = &inputs[0];
        let aged: FixtureConditionedView<'_> =
            first.project_latest(original, MonotonicNs::new(5 * SECOND_NS), limit)?;
        assert_eq!(
            (aged.interval().lower(), aged.interval().upper()),
            (base - 5, base + 14)
        );
        let (second, other) = &inputs[1];
        let mixed: [FixtureConditionedView<'_>; 2] = [
            first.project_latest(original, at, limit)?,
            second.project_latest(other, later, limit)?,
        ];
        assert_eq!(
            compare_conditioned(&mixed, at, ConfiguredQuorum::new(2)?).err(),
            Some(FixtureConditionedError::Chart)
        );
        let (third, row) = &inputs[2];
        assert!(third.history().project(row.context(), later, limit).is_ok());
        assert_eq!(
            third.project_latest(row, later, limit).err(),
            Some(FixtureConditionedError::Expired)
        );
        let current: Vec<FixtureConditionedView<'_>> = [0, 1, 3]
            .into_iter()
            .map(|index: usize| {
                let (source, anchor) = &inputs[index];
                source.project_latest(anchor, later, limit)
            })
            .collect::<Result<_, _>>()?;
        let retry: FixtureConditionedAgreement<'_, '_> =
            compare_conditioned(&current, later, quorum)?;
        assert_eq!(retry.threshold().working(), 3);
        assert_eq!(retry.selection().maximum_depth(), 2);
        assert!(retry.selection().strict_majority());
        assert_eq!(
            retry.selection().outcome(),
            FixtureOutcomeKind::InsufficientAgreement
        );
    }
    check_signed_lattice()?;
    check_loopback_overlap()
}

/// The complete outer witness contains three supporters and excludes the fourth.
/// # Errors
/// Refuse an absent witness.
/// # Panics
/// Check both bounds and the exact labels on the supplied signed chart.
fn check_anchor_supporters(
    comparison: &FixtureConditionedAgreement<'_, '_>,
    base: i64,
) -> TestResult {
    let witness: &FixtureWitness = comparison.selection().witnessed().ok_or("absent witness")?;
    assert_eq!(
        (witness.component_lower(), witness.component_upper()),
        (base + 6, base + 9)
    );
    assert_eq!(
        witness
            .supporters()
            .map(NonZeroU64::get)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    Ok(())
}

/// Test exact signed endpoints and one numerator unit on either side of zero.
/// # Errors
/// Propagate failed healthy lattice conversion or numerical construction.
/// # Panics
/// Require exact outer endpoints and refusal beyond either limit.
fn check_signed_lattice() -> TestResult {
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let limit: MonotonicDurationNs = horizon(SECOND_NS)?;
    let low: i128 = i128::from(i64::MIN) * 1_000_000_000;
    let high: i128 = i128::from(i64::MAX) * 1_000_000_000;
    for (phase, lo, hi) in [
        (-1, -1, 0),
        (0, 0, 0),
        (1, 0, 1),
        (low, i64::MIN, i64::MIN),
        (high, i64::MAX, i64::MAX),
    ] {
        let (source, row) = agreement_source(1, [1; 3], [phase; 3], terms, false)?;
        let view: FixtureConditionedView<'_> = source.project_latest(&row, at, limit)?;
        assert_eq!((view.interval().lower(), view.interval().upper()), (lo, hi));
        let (peer, same) = agreement_source(2, [1; 3], [phase; 3], terms, false)?;
        let pair: [FixtureConditionedView<'_>; 2] = [view, peer.project_latest(&same, at, limit)?];
        let result: FixtureConditionedAgreement<'_, '_> =
            compare_conditioned(&pair, at, ConfiguredQuorum::new(2)?)?;
        assert_eq!(
            result.guaranteed_overlap_q33(),
            (lo == hi).then_some((lo, hi))
        );
    }
    for phase in [low - 1, high + 1] {
        let (source, row) = agreement_source(1, [1; 3], [phase; 3], terms, false)?;
        assert_eq!(
            source.project_latest(&row, at, limit).err(),
            Some(FixtureConditionedError::Enclosure(
                FixtureEnclosureError::Unrepresentable
            ))
        );
    }
    Ok(())
}

/// Compare the same valid prefix at its supplied instant and one nanosecond later.
/// # Errors
/// Propagate invalid test settings or an unrepresentable instant.
/// # Panics
/// A short prefix cannot conceal a different projection instant.
fn check_short_population(
    views: &[FixtureConditionedView<'_>],
    at: MonotonicNs,
    quorum: ConfiguredQuorum,
) -> TestResult {
    use FixtureConditionedError::{Chart, Quorum};
    let short: Option<FixtureConditionedError> =
        Some(Quorum(QuorumError::InsufficientWorkingGroups));
    assert_eq!(compare_conditioned(&[], at, quorum).err(), short);
    let one: &[FixtureConditionedView<'_>] = &views[..1];
    assert_eq!(
        compare_conditioned(one, at, ConfiguredQuorum::new(1)?).err(),
        short
    );
    assert_eq!(compare_conditioned(one, at, quorum).err(), short);
    let later: MonotonicNs = at.checked_add(horizon(1)?)?;
    assert_eq!(compare_conditioned(one, later, quorum).err(), Some(Chart));
    assert_eq!(
        compare_conditioned(&views[..2], at, ConfiguredQuorum::new(3)?).err(),
        short
    );
    Ok(())
}

/// Four complete groups give two split pairs or two distinct maximum
/// components, even though each local overlap meets the saved minimum.
/// # Errors
/// Propagate construction and unexpected refusal of a valid comparison.
/// # Panics
/// Reject threshold reduction, chart substitution, duplicates and overflow.
#[test]
fn conditioned_agreement_keeps_population() -> TestResult {
    use FixtureConditionedError::{Batch, Chart};
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let limit: MonotonicDurationNs = horizon(SECOND_NS)?;
    for (geometry, q, outcome) in [
        (
            [(0, 1.0), (0, 1.0), (10, 1.0), (10, 1.0)],
            2,
            FixtureOutcomeKind::NoMajority,
        ),
        (
            [(5, 5.0), (5, 5.0), (2, 1.0), (8, 1.0)],
            3,
            FixtureOutcomeKind::UnsupportedAmbiguousFixture,
        ),
    ] {
        let quorum: ConfiguredQuorum = ConfiguredQuorum::new(q)?;
        let mut inputs: Vec<(FixtureConditionedSource, ExactObservationRow)> = Vec::new();
        for (index, (center, radius)) in geometry.into_iter().enumerate() {
            let terms: FixtureProjectionTerms =
                FixtureProjectionTerms::new(radius * Q33_SECOND, 0.0, 0.0)?;
            inputs.push(agreement_source(
                u64::try_from(index)? + 1,
                [1; 3],
                [center * 1_000_000_000; 3],
                terms,
                false,
            )?);
        }
        let views: Vec<FixtureConditionedView<'_>> = inputs
            .iter()
            .map(|(source, row)| source.project_latest(row, at, limit))
            .collect::<Result<_, _>>()?;
        let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, quorum)?;
        assert_eq!(result.threshold().required(), 3);
        assert_eq!(result.selection().minimum(), usize::from(q));
        assert_eq!(result.selection().population(), 4);
        assert_eq!(result.selection().maximum_depth(), usize::from(q));
        assert!(result.selection().minimum_met());
        assert_eq!(result.selection().outcome(), outcome);
        assert!(result.selection().witnessed().is_none());
        check_no_principal(&result, &[1, 2, 3, 4])?;
        assert_eq!(
            result.membership().roles(),
            [FixturePositionRole::ComparedOnly; 4]
        );
        assert_eq!(result.guaranteed_overlap_q33(), None);
        check_short_population(&views, at, quorum)?;
        let (first, anchor) = &inputs[0];
        let pair: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
        let repeated: Vec<FixtureConditionedView<'_>> = (0..17)
            .map(|_| first.project_latest(anchor, at, limit))
            .collect::<Result<_, _>>()?;
        assert_eq!(
            compare_conditioned(&repeated[..2], at, pair).err(),
            Some(Batch(BatchError::DuplicateLabel { later_index: 1 }))
        );
        assert_eq!(
            compare_conditioned(&repeated, at, pair).err(),
            Some(Batch(BatchError::CapacityExceeded))
        );
        for generations in [[2, 1, 1], [1, 2, 1], [1, 1, 2]] {
            let (other, row) = agreement_source(
                2,
                generations,
                [0; 3],
                FixtureProjectionTerms::new(0.0, 0.0, 0.0)?,
                false,
            )?;
            let mixed: [FixtureConditionedView<'_>; 2] = [
                first.project_latest(anchor, at, limit)?,
                other.project_latest(&row, at, limit)?,
            ];
            assert_eq!(compare_conditioned(&mixed, at, pair).err(), Some(Chart));
        }
    }
    check_declared_operators(at, limit)?;
    check_operator_support(at, limit)?;
    check_displacement(at, limit)?;
    check_distance_ceiling()?;
    check_initial_principal(at, limit)?;
    check_combination(limit)?;
    check_catalogue_positions(at, limit)?;
    check_reference_updates()?;
    check_tiny_correction(limit)?;
    check_inner_contact()
}

/// Original declarations, even for a group that does not vote. Start is the
/// first receipt in integral seconds. The first or final midpoint may lead
/// by half a nanosecond. The third observation arrives two seconds later. A fourth
/// observation is used only to present a longer, otherwise usable history.
#[derive(Clone, Copy)]
struct RefreshSeries {
    /// Source and operator identifiers are independent.
    label: u64,
    group: u64,
    /// The first declaration is generation 1 on one fixed path.
    generation: u64,
    /// Time in the laboratory monotonic frame.
    start: u64,
    half_early: bool,
    terminal_half: bool,
    /// Linear phase increment per whole second in numerator units.
    increment: i128,
    /// Corrected phase numerator and independently chosen radius in seconds.
    center: i128,
    distance: f64,
    /// The intermediate cutoff must survive even when it is not the earliest.
    middle_end: u64,
    /// Independent validity of the first and final rows, in whole seconds.
    outer_end: u64,
    /// A sign-only change still changes the declaration.
    growth: f64,
    stratum: u8,
    /// Independently alter a fit or its permitted projection span.
    precision: f64,
    horizon_ns: u64,
    rows: u64,
}

impl RefreshSeries {
    /// Set a new source with the same positive defaults as its neighbors.
    fn initial(label: u64, distance: f64) -> Self {
        Self {
            label,
            group: label,
            generation: 1,
            start: 1,
            half_early: false,
            terminal_half: false,
            increment: 0,
            center: 0,
            distance,
            middle_end: 16,
            outer_end: 14,
            growth: 0.0,
            stratum: 2,
            precision: 1.0,
            horizon_ns: 12 * SECOND_NS,
            rows: 3,
        }
    }

    /// Fit from all exact inputs, including a pulse at the second observation.
    /// # Errors
    /// Preserve fixture construction and history failures.
    fn collect(
        self,
        [configuration, clock, mapping]: [NonZeroU64; 3],
    ) -> TestResult<(FixtureConditionedSource, ExactObservationRow)> {
        let context: DeclaredObservationContext = DeclaredObservationContext::new(
            NonZeroU64::new(self.label).ok_or("source")?,
            configuration,
            NonZeroU64::new(self.generation).ok_or("association")?,
            clock,
            mapping,
            NonZeroU64::MIN,
        );
        let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context, 3)?;
        let mut terminal: Option<ExactObservationRow> = None;
        let terms: FixtureProjectionTerms =
            FixtureProjectionTerms::new(self.distance, 0.0, self.growth)?;
        for key in 1..=self.rows {
            let received: u64 = (self.start + key - 1) * SECOND_NS;
            let half: bool =
                (self.half_early && key == 1) || (self.terminal_half && key == self.rows);
            let phase: i128 = self.center
                + i128::from(key - 1) * self.increment
                + if key == 2 { 3 * DENOMINATOR / 1024 } else { 0 };
            let row: ExactObservationRow = ExactObservationRow::new(
                context,
                NonZeroU64::new(key).ok_or("key")?,
                received - u64::from(half),
                half,
                phase,
                1.0,
            )?;
            let at: MonotonicNs = MonotonicNs::new(received);
            let end: u64 = if key == 2 {
                self.middle_end
            } else {
                self.outer_end
            };
            source.append(
                row,
                self.precision,
                at,
                MonotonicNs::new(end * SECOND_NS),
                at,
                terms,
            )?;
            terminal = Some(row);
        }
        Ok((source, terminal.ok_or("missing row")?))
    }
}

/// Derive a genuine comparison for every event. Only the inner result is an
/// outcome from the refresh owner. No earlier failure counts as a refusal.
/// # Errors
/// Propagate fixture setup, observation, projection and comparison failures.
fn refresh_event(
    previous: Option<FixtureConditionedRefresh>,
    series: &[RefreshSeries],
    at_seconds: u64,
    minimum: u8,
    ceiling: f64,
) -> TestResult<Result<FixtureConditionedRefresh, CombineError>> {
    let support: Option<FixtureOperatorFaultBudget> = previous
        .is_none()
        .then_some(FixtureOperatorFaultBudget::NoFaults);
    refresh_with_profile(
        previous, series, at_seconds, minimum, ceiling, None, support,
    )
}

/// Build the exact views once for the ordinary and catalogue admission
/// paths. A caller can vary the roster without changing any fitted inputs.
/// # Errors
/// Propagate projection or observer failures with no replacement series.
fn with_refresh_views<T>(
    series: &[RefreshSeries],
    at_seconds: u64,
    minimum: u8,
    ceiling: f64,
    inspect: impl FnOnce(
        &FixtureConditionedAgreement<'_, '_>,
        &[FixturePrincipalStratum],
    ) -> TestResult<T>,
) -> TestResult<T> {
    with_chart_views(
        series,
        [NonZeroU64::MIN; 3],
        MonotonicNs::new(at_seconds * SECOND_NS),
        minimum,
        ceiling,
        inspect,
    )
}

/// Bind the actual observation rows to a chosen chart before any projection.
/// # Errors
/// Preserve original source, time, comparison and observer failures.
fn with_chart_views<T>(
    series: &[RefreshSeries],
    chart: [NonZeroU64; 3],
    at: MonotonicNs,
    minimum: u8,
    ceiling: f64,
    inspect: impl FnOnce(
        &FixtureConditionedAgreement<'_, '_>,
        &[FixturePrincipalStratum],
    ) -> TestResult<T>,
) -> TestResult<T> {
    let mut histories: Vec<(FixtureConditionedSource, ExactObservationRow)> = Vec::new();
    let mut strata: Vec<FixturePrincipalStratum> = Vec::new();
    for &input in series {
        histories.push(input.collect(chart)?);
        strata.push(FixturePrincipalStratum::new(
            NonZeroU64::new(input.label).ok_or("label")?,
            input.stratum,
        )?);
    }
    let mut views: Vec<FixtureConditionedView<'_>> = Vec::new();
    for ((source, row), input) in histories.iter().zip(series) {
        let group: time_core::DeclaredOperator =
            time_core::DeclaredOperator::new(NonZeroU64::new(input.group).ok_or("operator")?);
        views.push(
            source
                .project_latest(row, at, horizon(input.horizon_ns)?)?
                .for_operator(group),
        );
    }
    let agreement: FixtureConditionedAgreement<'_, '_> = FixtureRootDistanceLimit::new(ceiling)?
        .compare(&views, at, ConfiguredQuorum::new(minimum)?)?;
    inspect(&agreement, &strata)
}

/// Select drift only at the first complete agreement. Subsequent comparisons
/// cannot replace the profile or inject external rate observations.
/// # Errors
/// Preserve all acquisition failures separately from admission.
/// # Panics
/// Require the same profile to be refused on standalone combination.
fn refresh_with_profile(
    previous: Option<FixtureConditionedRefresh>,
    series: &[RefreshSeries],
    at_seconds: u64,
    minimum: u8,
    ceiling: f64,
    profile: Option<FixtureFrequencyProfile>,
    support: Option<FixtureOperatorFaultBudget>,
) -> TestResult<Result<FixtureConditionedRefresh, CombineError>> {
    with_refresh_views(
        series,
        at_seconds,
        minimum,
        ceiling,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult<Result<FixtureConditionedRefresh, CombineError>> {
            if let Some(state) = previous {
                assert!(profile.is_none() && support.is_none());
                return Ok(state.advance(agreement, strata));
            }
            let settings: CombineSettings = CombineSettings::new(
                FixturePrincipalParameters::new(1.0 / 32.0, 0.0)?,
                FixtureCombinationParameters::new(1.0, 0.0)?,
                1.0,
            )?;
            let settings: CombineSettings = match support {
                Some(budget) => settings.with_operator_support(budget),
                None => settings,
            };
            let settings: CombineSettings = if let Some(request) = profile {
                let enabled: CombineSettings = settings.with_frequency_profile(request);
                assert!(enabled.frequency_requested());
                assert_eq!(
                    agreement.initial_combination(enabled, strata).err(),
                    Some(CombineError::FrequencyRequiresRefresh)
                );
                enabled
            } else {
                assert!(!settings.frequency_requested());
                settings
            };
            Ok(agreement.begin_refresh(settings, strata))
        },
    )
}

/// Source B wins on the initial distance. One new A multiplies A's score
/// by B/(1/32 + 1/32). Exactly ten cannot dislodge B. Updating B repeats
/// the ratio, so A's earlier credit, still pending, must now be consumed.
/// One binary64 step higher switches at once. Updating B after that switch
/// cannot spend A's observation a second time.
/// # Errors
/// Propagate any setup, agreement or refresh refusal.
/// # Panics
/// Check each actual result against the exact sequence including exhaustion.
fn check_reference_updates() -> TestResult {
    use time_core::FixturePrincipalOutcomeKind::{
        ReferenceReady, RetainedWithoutNewEstimate, Unavailable,
    };
    let a: RefreshSeries = RefreshSeries::initial(41, 3.0 / 4.0);
    let b: RefreshSeries = RefreshSeries::initial(17, 5.0 / 8.0);
    for (distance, shift, middle, winner, last) in [
        (
            b.distance,
            0,
            RetainedWithoutNewEstimate,
            Some(1),
            ReferenceReady,
        ),
        (
            b.distance.next_up(),
            0,
            ReferenceReady,
            Some(0),
            RetainedWithoutNewEstimate,
        ),
        (
            b.distance,
            2 * DENOMINATOR,
            Unavailable,
            None,
            ReferenceReady,
        ),
    ] {
        let start: RefreshSeries = RefreshSeries { distance, ..b };
        let new_a: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            distance: 1.0 / 32.0,
            center: shift,
            ..a
        };
        let new_b: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 5,
            center: shift,
            ..start
        };
        let initial: FixtureConditionedRefresh = refresh_event(None, &[a, start], 3, 2, 1.0)??;
        assert!(initial.frequency().is_none());
        assert_eq!(
            initial.frequency_at_close(MonotonicNs::new(3 * SECOND_NS))?,
            None
        );
        assert_eq!(
            initial.frequency_at_close(MonotonicNs::new(3 * SECOND_NS - 1)),
            Err(CombineError::Frequency(
                FixtureFrequencyError::QueryBeforeReference
            ))
        );
        let seed: FixtureReferenceUpdate = initial.observation();
        let first: FixtureConditionedRefresh =
            refresh_event(Some(initial), &[new_a, start], 5, 2, 1.0)??;
        let retained: FixtureReferenceUpdate = first.observation();
        let final_state: FixtureConditionedRefresh =
            refresh_event(Some(first), &[new_a, new_b], 7, 2, 1.0)??;
        for (update, changed, kind, selected) in [
            (seed, None, ReferenceReady, Some(1)),
            (retained, Some(0), middle, winner),
            (final_state.observation(), Some(1), last, Some(0)),
        ] {
            assert_eq!(update.kind(), kind);
            assert_eq!(update.updated_position(), changed);
            assert_eq!(update.principal_position(), selected);
            assert_eq!(update.estimate().is_some(), kind == ReferenceReady);
            if let Some(estimate) = update.estimate() {
                assert_eq!(Some(estimate.principal_position()), selected);
                assert_eq!(estimate.statuses().len(), 2);
                assert!(estimate.operator_support().is_some());
                // Equal weights within a source and symmetric residuals give
                // zero slope and center + 1/1024 for both fitted inputs.
                let expected: f64 = if changed.is_some() && shift != 0 {
                    2.0
                } else {
                    0.0
                } + PULSE_SECONDS;
                check_mean(
                    estimate.phase_seconds(),
                    estimate.phase_roundoff_seconds(),
                    [expected; 2],
                    4.0 * f64::EPSILON,
                );
            }
        }
        assert_eq!(
            refresh_event(Some(final_state), &[new_a, new_b], 7, 2, 1.0)?.err(),
            Some(CombineError::Complete),
        );
    }
    check_refresh_refusals(a, b)?;
    check_refresh_frequency(a, b)?;
    check_forecast_difference(a, b)?;
    check_lost_reference()
}

/// A single clock-error rate of 1/8 s/s makes a two-second contribution
/// of exactly 1/4 s before adding skew and disagreement.
/// # Errors
/// Propagate any unsupported age or declared limit.
fn frequency_profile(skew: f64, cap: f64, age_ns: u64) -> TestResult<FixtureFrequencyProfile> {
    Ok(FixtureFrequencyProfile::new(
        skew,
        0.125,
        cap,
        horizon(age_ns)?,
    )?)
}

/// Read only the outcome issued by the actual refresh owner.
/// # Errors
/// Fail the test if learning was silently disabled.
fn frequency_of(state: &FixtureConditionedRefresh) -> TestResult<FixtureConditionedFrequency> {
    state
        .frequency()
        .copied()
        .ok_or_else(|| "missing drift decision".into())
}

/// Initial and intermediate observations plus the sole final owner.
type FrequencySequence = (
    FixtureConditionedFrequency,
    FixtureConditionedFrequency,
    FixtureConditionedRefresh,
);

/// A first or legitimately restarted model takes the fitted rate and
/// its arithmetic error unchanged. The residual subtracts identical values.
/// # Errors
/// Require the earned update and original forecast on this comparison.
/// # Panics
/// Distinguish missing, exchanged or recomputed error terms.
fn check_rate_initialization(state: &FixtureConditionedRefresh) -> TestResult {
    let update: FixtureReferenceUpdate = state.observation();
    let estimate: &FixtureConditionedCombination = update.estimate().ok_or("initial estimate")?;
    let status: FixtureConditionedFrequency = frequency_of(state)?;
    assert_eq!(status.forecast_difference(), None);
    let model: &FixtureConditionedForecast = status.forecast()?;
    let inherited: f64 = estimate.rate_roundoff_seconds_per_second();
    assert!(inherited > 0.0);
    assert_eq!(
        model.mean_roundoff_seconds_per_second().to_bits(),
        inherited.to_bits()
    );
    assert_eq!(model.skew_roundoff_seconds_per_second().to_bits(), 0);
    assert_eq!(model.residual_roundoff_seconds_per_second().to_bits(), 0);
    Ok(())
}

/// Start with B, replace A first and update B last. Each comparison must
/// keep the single profile chosen before the first reduction.
/// # Errors
/// Preserve any construction, admission or projection failure.
/// # Panics
/// Require each acknowledged endpoint to survive at its projection time.
fn frequency_sequence(
    a: RefreshSeries,
    b: RefreshSeries,
    replacement: RefreshSeries,
    profile: FixtureFrequencyProfile,
) -> TestResult<FrequencySequence> {
    let first: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &[a, b],
        3,
        2,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::NoFaults),
    )??;
    first.check_frequency_at_close(MonotonicNs::new(3 * SECOND_NS))?;
    check_rate_initialization(&first)?;
    let initial: FixtureConditionedFrequency = frequency_of(&first)?;
    let middle: FixtureConditionedRefresh =
        refresh_event(Some(first), &[replacement, b], 5, 2, 1.0)??;
    middle.check_frequency_at_close(MonotonicNs::new(5 * SECOND_NS))?;
    let pending: FixtureConditionedFrequency = frequency_of(&middle)?;
    let latest: RefreshSeries = RefreshSeries {
        start: 5,
        generation: 2,
        ..b
    };
    let last: FixtureConditionedRefresh =
        refresh_event(Some(middle), &[replacement, latest], 7, 2, 1.0)??;
    last.check_frequency_at_close(MonotonicNs::new(7 * SECOND_NS))?;
    Ok((initial, pending, last))
}

/// Check initial learning and the next comparison with no fresh credit.
/// # Errors
/// Propagate missing retention or clock failures.
/// # Panics
/// Require the original row and age with exactly two seconds of growth.
fn check_seed_prediction(
    initial: &FixtureConditionedFrequency,
    pending: &FixtureConditionedFrequency,
) -> TestResult {
    assert_eq!(initial.forecast_difference(), None);
    assert_eq!(pending.forecast_difference(), None);
    assert_eq!(
        initial.admission(),
        FixtureFrequencyAdmission::Accepted {
            emitted_round: NonZeroU64::MIN
        }
    );
    let seed: &FixtureConditionedForecast = initial.forecast()?;
    assert_eq!(seed.principal_position(), 1);
    assert_eq!(seed.newest_row().context().logical_source().get(), 17);
    assert_eq!(seed.received_at(), MonotonicNs::new(3 * SECOND_NS));
    assert_eq!(seed.mean_seconds_per_second().abs().to_bits(), 0);
    assert_eq!(seed.skew_seconds_per_second().to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        pending.admission(),
        FixtureFrequencyAdmission::NoReady {
            emitted_round: NonZeroU64::new(2)
        }
    );
    let retained: &FixtureConditionedForecast = pending.forecast()?;
    assert_eq!(retained.emitted_round(), NonZeroU64::MIN);
    assert_eq!(retained.received_at(), seed.received_at());
    assert_eq!(retained.projected_at(), seed.projected_at());
    assert_eq!(retained.evaluated_at(), MonotonicNs::new(5 * SECOND_NS));
    assert_eq!(retained.evidence_age(), horizon(2 * SECOND_NS)?);
    assert_eq!(
        retained.nominal_phase_seconds().to_bits(),
        seed.anchor_phase_seconds().to_bits()
    );
    assert_eq!(
        retained.added_growth_seconds().to_bits(),
        2.25_f64.to_bits()
    );
    assert!((2.25..=2.25 + 32.0 * f64::EPSILON).contains(&retained.added_growth_upper_seconds()));
    Ok(())
}

/// The pulse is symmetric. The tilted three-point line therefore has
/// exactly the injected slope. The equal positive skews give gain 3/4,
/// residual f/4 and added disagreement sqrt(3)|f|/4. The integral powers
/// of two below need no tolerance for the nominal rate and residual.
/// # Errors
/// Propagate rejected or missing earned estimates.
/// # Panics
/// Distinguish the actual pending position, arrival, projection and model.
fn check_earned_rate(
    a: RefreshSeries,
    b: RefreshSeries,
    next: RefreshSeries,
    rate: f64,
) -> TestResult {
    let (initial, pending, last): FrequencySequence =
        frequency_sequence(a, b, next, frequency_profile(1.0, 12.0, 10 * SECOND_NS)?)?;
    check_seed_prediction(&initial, &pending)?;
    let actual: FixtureConditionedFrequency = frequency_of(&last)?;
    assert_eq!(actual, frequency_of(&last)?);
    let emitted_round: NonZeroU64 = NonZeroU64::new(3).ok_or("ordinal")?;
    assert_eq!(
        actual.admission(),
        FixtureFrequencyAdmission::Accepted { emitted_round }
    );
    let update: FixtureReferenceUpdate = last.observation();
    let estimate: &FixtureConditionedCombination = update.estimate().ok_or("earned reference")?;
    assert_eq!(
        estimate.statuses(),
        &[Contribution::Principal, Contribution::DistanceExcluded]
    );
    let learned: &FixtureConditionedForecast = actual.forecast()?;
    assert_eq!(learned.emitted_round(), emitted_round);
    assert_eq!(learned.principal_position(), 0);
    let row: &ExactObservationRow = learned.newest_row();
    assert_eq!(row.context().logical_source().get(), 41);
    assert_eq!(row.context().association_generation().get(), 2);
    assert_eq!(row.observation_key().get(), 3);
    assert_eq!(row.reference_whole_ns(), 5 * SECOND_NS);
    assert!(!row.reference_half());
    assert_eq!(learned.received_at(), MonotonicNs::new(5 * SECOND_NS));
    assert_eq!(learned.projected_at(), MonotonicNs::new(7 * SECOND_NS));
    assert_eq!(learned.evaluated_at(), learned.projected_at());
    assert_eq!(learned.evidence_age(), horizon(2 * SECOND_NS)?);
    assert_eq!(learned.added_growth_seconds().to_bits(), 0);
    assert_eq!(
        estimate.phase_rate_seconds_per_second().to_bits(),
        rate.to_bits()
    );
    assert_eq!(
        learned.mean_seconds_per_second().to_bits(),
        (0.75 * rate).to_bits()
    );
    assert_eq!(
        learned.residual_seconds_per_second().to_bits(),
        (0.25 * rate).to_bits()
    );
    let expected: f64 = 1.0 + 3.0_f64.sqrt() * rate.abs() / 4.0;
    assert!((learned.skew_seconds_per_second() - expected).abs() <= 2.0 * f64::EPSILON);
    let phase: f64 = PULSE_SECONDS + 4.0 * rate;
    check_mean(
        learned.nominal_phase_seconds(),
        learned.phase_roundoff_seconds(),
        [phase; 2],
        4.0 * f64::EPSILON,
    );
    assert_eq!(
        learned.anchor_phase_seconds().to_bits(),
        estimate.phase_seconds().to_bits()
    );
    assert_eq!(
        learned.anchor_roundoff_seconds().to_bits(),
        estimate.phase_roundoff_seconds().to_bits()
    );
    assert_eq!(
        learned.phase_standard_deviation_seconds().to_bits(),
        estimate.phase_standard_deviation_seconds().to_bits()
    );
    assert_eq!(
        learned
            .rate_standard_deviation_seconds_per_second()
            .to_bits(),
        estimate
            .rate_standard_deviation_seconds_per_second()
            .to_bits()
    );
    for error in [
        learned.mean_roundoff_seconds_per_second(),
        learned.skew_roundoff_seconds_per_second(),
        learned.residual_roundoff_seconds_per_second(),
    ] {
        assert!(error > 0.0 && error < 1.0e-11);
    }
    assert_eq!(format!("{actual:?}"), "FixtureConditionedFrequency { .. }");
    assert_eq!(format!("{learned:#?}"), "FixtureConditionedForecast { .. }");
    check_closing_rate(&last, &actual, rate)?;
    Ok(())
}

/// Evaluate the same learned model at its origin and one second later.
/// # Errors
/// Reject a missing model, a missing close or a clock conversion failure.
/// # Panics
/// Require a new evaluation with the earned row, rate and original clock.
fn check_closing_rate(
    state: &FixtureConditionedRefresh,
    original: &FixtureConditionedFrequency,
    rate: f64,
) -> TestResult {
    let learned: &FixtureConditionedForecast = original.forecast()?;
    assert!(original.closing_forecast().is_none());
    let coincident: FixtureConditionedFrequency = state
        .frequency_at_close(learned.evaluated_at())?
        .ok_or("profile")?;
    assert_eq!(coincident.closing_forecast().as_ref(), Some(learned));
    assert_ne!(&coincident, original);
    let closing: MonotonicNs = MonotonicNs::new(8 * SECOND_NS);
    let checked: FixtureConditionedFrequency =
        state.frequency_at_close(closing)?.ok_or("profile")?;
    let point: FixtureConditionedForecast = checked.closing_forecast().ok_or("closing point")?;
    assert_eq!(checked.admission(), original.admission());
    assert_eq!(checked.forecast()?, learned);
    assert_eq!(point.evaluated_at(), closing);
    assert_eq!(point.evidence_age(), horizon(3 * SECOND_NS)?);
    assert_eq!(point.received_at(), learned.received_at());
    assert_eq!(point.projected_at(), learned.projected_at());
    assert_eq!(point.emitted_round(), learned.emitted_round());
    assert_eq!(point.newest_row().context(), learned.newest_row().context());
    assert_eq!(
        point.newest_row().observation_key(),
        learned.newest_row().observation_key()
    );
    assert_eq!(
        point.mean_seconds_per_second().to_bits(),
        (0.75 * rate).to_bits()
    );
    let phase: f64 = PULSE_SECONDS + 4.75 * rate;
    check_mean(
        point.nominal_phase_seconds(),
        point.phase_roundoff_seconds(),
        [phase; 2],
        4.0 * f64::EPSILON,
    );
    let growth: f64 = 1.125 + (3.0_f64.sqrt() + 1.0) * rate.abs() / 4.0;
    assert!((point.added_growth_seconds() - growth).abs() <= 4.0 * f64::EPSILON);
    assert!(point.added_growth_upper_seconds() >= growth);
    // These nonzero rates contribute additional arithmetic error over one second.
    assert!(point.phase_roundoff_seconds() > learned.phase_roundoff_seconds());
    assert_eq!(&frequency_of(state)?, original);
    Ok(())
}

/// Isolate the old operand's expiry, then the incoming record's own age.
/// An expired model can restart only on a genuine new measurement.
/// # Errors
/// Propagate any missing comparison, model or declared time.
/// # Panics
/// Check exact admission and the immediate neighbors of every cutoff.
fn check_frequency_limits(a: RefreshSeries, b: RefreshSeries, next: RefreshSeries) -> TestResult {
    use FixtureFrequencyError::{Expired, QueryBeforeReference};
    let ordinal: NonZeroU64 = NonZeroU64::new(3).ok_or("ordinal")?;
    let accepted: FixtureFrequencyAdmission = FixtureFrequencyAdmission::Accepted {
        emitted_round: ordinal,
    };
    let refused: FixtureFrequencyAdmission = FixtureFrequencyAdmission::Refused {
        emitted_round: ordinal,
        reason: Expired,
    };
    let final_time: u64 = 7 * SECOND_NS;
    for (maximum, expected) in [
        (2 * SECOND_NS - 1, refused),
        (2 * SECOND_NS, refused),
        (2 * SECOND_NS + 1, accepted),
    ] {
        let (_, pending, last): FrequencySequence =
            frequency_sequence(a, b, next, frequency_profile(1.0, 12.0, maximum)?)?;
        let status: FixtureConditionedFrequency = frequency_of(&last)?;
        assert_eq!(status.admission(), expected);
        assert!(last.observation().estimate().is_some());
        if expected == accepted {
            assert!(pending.forecast().is_ok());
            check_rate_initialization(&last)?;
            let new: &FixtureConditionedForecast = status.forecast()?;
            assert_eq!(
                new.mean_seconds_per_second().to_bits(),
                (1.0_f64 / 512.0).to_bits()
            );
            assert_eq!(new.residual_seconds_per_second().to_bits(), 0);
            assert_eq!(new.emitted_round(), ordinal);
            assert_eq!(
                last.frequency_at_close(MonotonicNs::new(final_time + 1)),
                Err(CombineError::Frequency(Expired))
            );
            assert_eq!(
                last.check_frequency_at_close(MonotonicNs::new(final_time + 1)),
                Err(CombineError::Frequency(Expired))
            );
        } else {
            assert_eq!(pending.forecast().err(), Some(Expired));
            assert_eq!(status.forecast().err(), Some(Expired));
            let closed: FixtureConditionedFrequency = last
                .frequency_at_close(MonotonicNs::new(final_time))?
                .ok_or("profile")?;
            assert_eq!(closed, status);
            assert!(closed.closing_forecast().is_none());
        }
    }
    let (_, pending, last): FrequencySequence =
        frequency_sequence(a, b, next, frequency_profile(1.0, 12.0, 4 * SECOND_NS + 1)?)?;
    let prior: &FixtureConditionedForecast = pending.forecast()?;
    assert_eq!(prior.evidence_age(), horizon(2 * SECOND_NS)?);
    let model: FixtureConditionedFrequency = frequency_of(&last)?;
    assert_eq!(model.admission(), accepted);
    assert_eq!(
        model.forecast()?.mean_seconds_per_second().to_bits(),
        (3.0_f64 / 2048.0).to_bits()
    );
    assert_eq!(
        last.frequency_at_close(MonotonicNs::new(final_time - 1)),
        Err(CombineError::Frequency(QueryBeforeReference))
    );
    assert_eq!(
        last.check_frequency_at_close(MonotonicNs::new(final_time - 1)),
        Err(CombineError::Frequency(QueryBeforeReference))
    );
    for closing in [final_time + 1, final_time + 2] {
        assert_eq!(
            last.frequency_at_close(MonotonicNs::new(closing)),
            Err(CombineError::Frequency(Expired))
        );
        assert_eq!(
            last.check_frequency_at_close(MonotonicNs::new(closing)),
            Err(CombineError::Frequency(Expired))
        );
        assert_eq!(frequency_of(&last)?, model);
    }

    // The upper enclosure is slightly larger than 2 * (1 + 1/8).
    // Reusing the nominal value in admission would miss equality here.
    let limit: f64 = prior.added_growth_upper_seconds();
    assert!(limit > 2.25);
    for (cap, available) in [
        (limit.next_down(), false),
        (limit, false),
        (limit.next_up(), true),
    ] {
        let (_, middle, recovered): FrequencySequence =
            frequency_sequence(a, b, next, frequency_profile(1.0, cap, 10 * SECOND_NS)?)?;
        assert_eq!(
            middle.forecast().err(),
            if available { None } else { Some(Expired) }
        );
        let renewed: FixtureConditionedFrequency = frequency_of(&recovered)?;
        assert_eq!(renewed.admission(), accepted);
        check_rate_initialization(&recovered)?;
        assert_eq!(
            renewed.forecast()?.mean_seconds_per_second().to_bits(),
            (1.0_f64 / 512.0).to_bits()
        );
    }
    Ok(())
}

/// A pair of equal skews combines to 1/sqrt(2). The next eligible rate
/// comes from only A with skew 1. A refused measurement must neither erase
/// the previous model nor renew its age. A separate trial loses all overlap.
/// # Errors
/// Preserve the exact admission, clock and arithmetic failures.
/// # Panics
/// Distinguish model age, loss of agreement and exhausted credit.
fn check_refresh_frequency(a: RefreshSeries, b: RefreshSeries) -> TestResult {
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 1.0 / 32.0,
        increment: DENOMINATOR / 512,
        ..a
    };
    check_earned_rate(a, b, next, 1.0 / 512.0)?;
    check_earned_rate(
        a,
        b,
        RefreshSeries {
            increment: -next.increment,
            ..next
        },
        -1.0 / 512.0,
    )?;
    check_frequency_limits(a, b, next)?;
    let two: RefreshSeries = RefreshSeries {
        distance: 21.0 / 32.0,
        ..a
    };
    let ordinal: NonZeroU64 = NonZeroU64::new(3).ok_or("ordinal")?;
    for cap in [7.0 / 8.0, 1.0_f64.next_down(), 1.0, 1.0_f64.next_up()] {
        let (initial, _, last): FrequencySequence =
            frequency_sequence(two, b, next, frequency_profile(cap, 12.0, 10 * SECOND_NS)?)?;
        let original: &FixtureConditionedForecast = initial.forecast()?;
        assert!(
            (original.skew_seconds_per_second() - std::f64::consts::FRAC_1_SQRT_2).abs()
                < f64::EPSILON
        );
        let current: FixtureConditionedFrequency = frequency_of(&last)?;
        assert!(last.observation().estimate().is_some());
        if cap < 1.0 {
            assert_eq!(current.forecast_difference(), None);
            assert_eq!(
                current.admission(),
                FixtureFrequencyAdmission::Refused {
                    emitted_round: ordinal,
                    reason: FixtureFrequencyError::MeasuredSkew,
                }
            );
            let retained: &FixtureConditionedForecast = current.forecast()?;
            assert_eq!(retained.emitted_round(), NonZeroU64::MIN);
            assert_eq!(retained.evidence_age(), horizon(4 * SECOND_NS)?);
            assert_eq!(retained.principal_position(), 1);
            assert_eq!(
                retained.skew_seconds_per_second().to_bits(),
                original.skew_seconds_per_second().to_bits()
            );
            assert_eq!(retained.projected_at(), original.projected_at());
            // Reject the new skew and keep aging the first model through close.
            let at: MonotonicNs = MonotonicNs::new(8 * SECOND_NS);
            let closed: FixtureConditionedFrequency =
                last.frequency_at_close(at)?.ok_or("profile")?;
            assert_eq!(closed.admission(), current.admission());
            assert_eq!(closed.forecast()?, retained);
            let point: FixtureConditionedForecast =
                closed.closing_forecast().ok_or("retained closing point")?;
            assert_eq!(point.emitted_round(), NonZeroU64::MIN);
            assert_eq!(point.principal_position(), 1);
            assert_eq!(
                point.newest_row().context(),
                original.newest_row().context()
            );
            assert_eq!(point.received_at(), MonotonicNs::new(3 * SECOND_NS));
            assert_eq!(point.projected_at(), MonotonicNs::new(3 * SECOND_NS));
            assert_eq!(point.evaluated_at(), at);
            assert_eq!(point.evidence_age(), horizon(5 * SECOND_NS)?);
            let growth: f64 = 5.0 * (std::f64::consts::FRAC_1_SQRT_2 + 0.125);
            assert!((point.added_growth_seconds() - growth).abs() <= 8.0 * f64::EPSILON);
            assert_eq!(frequency_of(&last)?, current);
        } else {
            assert_eq!(
                current.admission(),
                FixtureFrequencyAdmission::Accepted {
                    emitted_round: ordinal
                }
            );
            assert_eq!(current.forecast()?.emitted_round(), ordinal);
            // The prior's squared skew is 1/2 and the new skew is one. The
            // expected gain is (3/2)/(3/2 + 1).
            let expected: f64 = (3.0 / 5.0) / 512.0;
            let learned: f64 = current.forecast()?.mean_seconds_per_second();
            assert!((learned - expected).abs() <= 4.0 * f64::EPSILON * expected);
        }
    }
    check_frequency_origin(a, b, next, ordinal)
}

/// Keep half ticks distinct from the original receive and lose a vote
/// without changing the reference on a disjoint renewal.
/// # Errors
/// Propagate the actual projection or admission error.
/// # Panics
/// Check the selected row, observation age and unchanged earning round.
fn check_frequency_origin(
    a: RefreshSeries,
    b: RefreshSeries,
    next: RefreshSeries,
    ordinal: NonZeroU64,
) -> TestResult {
    let profile: FixtureFrequencyProfile = frequency_profile(1.0, 12.0, 10 * SECOND_NS)?;
    let half: RefreshSeries = RefreshSeries {
        terminal_half: true,
        ..next
    };
    let (_, _, final_state): FrequencySequence = frequency_sequence(a, b, half, profile)?;
    let observed: FixtureConditionedFrequency = frequency_of(&final_state)?;
    let forecast: &FixtureConditionedForecast = observed.forecast()?;
    assert_eq!(forecast.received_at(), MonotonicNs::new(5 * SECOND_NS));
    assert_eq!(
        forecast.newest_row().reference_whole_ns(),
        5 * SECOND_NS - 1
    );
    assert!(forecast.newest_row().reference_half());
    let disjoint: RefreshSeries = RefreshSeries {
        center: 2 * DENOMINATOR,
        ..next
    };
    let (_, without_vote, last): FrequencySequence = frequency_sequence(a, b, disjoint, profile)?;
    assert_eq!(
        without_vote.admission(),
        FixtureFrequencyAdmission::NoReady {
            emitted_round: NonZeroU64::new(2)
        }
    );
    let replacement: FixtureConditionedFrequency = frequency_of(&last)?;
    assert_eq!(replacement.forecast_difference(), None);
    assert!(last.observation().estimate().is_none());
    assert_eq!(
        replacement.admission(),
        FixtureFrequencyAdmission::NoReady {
            emitted_round: Some(ordinal)
        }
    );
    assert_eq!(
        replacement.forecast()?.evidence_age(),
        horizon(4 * SECOND_NS)?
    );
    assert_eq!(replacement.forecast()?.emitted_round(), NonZeroU64::MIN);
    Ok(())
}

/// B alone contributes to the initial fit, with slope 1/512 and the mean
/// pulse 1/1024. At three seconds its fitted center is 2/512 + 1/1024,
/// whereas its raw center is 2/512. Replace both sources at a common offset.
/// The first renewal loses agreement and the second earns a new fit.
/// # Errors
/// Preserve construction, admission and missing observation failures.
/// # Panics
/// Require exact signed ticks in both directions and across zero, and the
/// same comparison on a delayed close with a different forecast.
fn check_forecast_difference(a: RefreshSeries, b: RefreshSeries) -> TestResult {
    const Q: i128 = 1 << 33;
    let profile: FixtureFrequencyProfile = frequency_profile(1.0, 12.0, 10 * SECOND_NS)?;
    for shift in [-8_i128, 2, 8] {
        let state: FixtureConditionedRefresh = shifted_reference(a, b, shift, profile)?;
        let status: FixtureConditionedFrequency = frequency_of(&state)?;
        let value: FixtureForecastDifference = status
            .forecast_difference()
            .ok_or("missing forecast comparison")??;
        // At seven seconds the former rate has run for six seconds since
        // the first row. Growth is 4 × (1 + 1/8). The old displacement
        // contains the pulse. Rounding the old displacement, projected
        // phase and added growth outward costs one tick apiece.
        let center: i128 = shift * Q - 6 * (Q / 512) - Q / 1024;
        let radius: i128 = Q / 4 + 5 * (Q / 8) + Q / 1024 + 9 * (Q / 2) + 3;
        assert_eq!(value.bounds_q33(), (center - radius, center + radius));
        assert_eq!(value.prior_round(), NonZeroU64::MIN);
        assert_eq!(format!("{value:?}"), "FixtureForecastDifference { .. }");
        let closed: FixtureConditionedFrequency = state
            .frequency_at_close(MonotonicNs::new(8 * SECOND_NS))?
            .ok_or("profile")?;
        let closing: FixtureConditionedForecast = closed.closing_forecast().ok_or("close")?;
        assert_ne!(&closing, status.forecast()?);
        assert_eq!(closed.forecast_difference(), Some(Ok(value)));
    }
    check_latest_earned_prediction(profile)?;
    check_witness_renewals(profile)?;
    check_retained_dissenter_joins(profile)?;
    check_expired_prefix(profile)?;
    check_expired_representative(profile)?;
    check_credit_across_expiry()?;
    check_initial_gap(profile)?;
    check_gap_layout()?;
    check_expired_principal(profile)?;
    check_prediction_phase_limit(profile)?;
    check_support_required(a, b, profile)?;
    check_difference_limits(a, b)
}

/// Earn three consecutive estimates. A's first renewal changes its
/// distance. B's renewal then clears the switching score of ten.
/// # Errors
/// Preserve the first failure to construct, select or learn.
/// # Panics
/// Require the last comparison to use A's second model and its own radius.
fn check_latest_earned_prediction(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};

    const Q: i128 = 1 << 33;
    let a: RefreshSeries = RefreshSeries::initial(41, 0.5);
    let b: RefreshSeries = RefreshSeries::initial(17, 0.75);
    let second: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 5.0 / 8.0,
        ..a
    };
    let third: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        distance: 1.0 / 64.0,
        ..b
    };
    let seed: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &[a, b],
        3,
        2,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::NoFaults),
    )??;
    check_rate_initialization(&seed)?;
    let renewed: FixtureConditionedRefresh = refresh_event(Some(seed), &[second, b], 5, 2, 1.0)??;
    let middle: FixtureConditionedFrequency = frequency_of(&renewed)?;
    assert_eq!(middle.forecast()?.emitted_round().get(), 2);
    assert_eq!(middle.forecast()?.principal_position(), 0);
    let first: FixtureForecastDifference =
        middle.forecast_difference().ok_or("first comparison")??;
    assert_eq!(first.prior_round(), NonZeroU64::MIN);
    assert_eq!(first.witness(0), Some(Renewed));
    assert_eq!(first.witness(1), Some(Retained));
    assert_eq!(first.witness(2), None);
    let last: FixtureConditionedRefresh =
        refresh_event(Some(renewed), &[second, third], 7, 2, 1.0)??;
    let status: FixtureConditionedFrequency = frequency_of(&last)?;
    assert_eq!(status.forecast()?.emitted_round().get(), 3);
    assert_eq!(status.forecast()?.principal_position(), 1);
    let difference: FixtureForecastDifference =
        status.forecast_difference().ok_or("second comparison")??;
    // Two equal unit skews and zero slopes preserve unit skew. At t=7
    // only two seconds of growth apply. Each fitted center is one pulse
    // above the raw center, while the new support uses the raw radius.
    let center: i128 = -Q / 1024;
    let radius: i128 = Q / 64 + 5 * (Q / 8) + Q / 1024 + 9 * (Q / 4) + 3;
    assert_eq!(difference.prior_round().get(), 2);
    assert_eq!(difference.bounds_q33(), (center - radius, center + radius));
    assert_eq!(difference.witness(0), Some(Retained));
    assert_eq!(difference.witness(1), Some(Renewed));
    assert_eq!(difference.witness(usize::MAX), None);
    assert_eq!(first.witness(0), Some(Renewed));
    Ok(())
}

/// Renew the dissenting group and its sibling before the winning group.
/// # Errors
/// Preserve the first failure to construct, project, select or learn.
/// # Panics
/// Count replacements since the seed, even across unearned events.
/// Both distant witnesses still vote. Only one has a new series.
fn check_witness_renewals(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};

    let mut series: [RefreshSeries; 5] = [
        RefreshSeries::initial(41, 0.75),
        RefreshSeries {
            group: 41,
            ..RefreshSeries::initial(7, 0.75)
        },
        RefreshSeries::initial(53, 0.875),
        RefreshSeries::initial(17, 0.625),
        RefreshSeries::initial(23, 0.875),
    ];
    let mut state: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &series,
        3,
        3,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::OneFault),
    )??;
    // Position three stays principal. Only its own replacement earns the
    // next estimate. Position zero moves two seconds outside the cluster.
    for (position, start) in [(0_usize, 3_u64), (1, 5), (2, 7), (3, 9)] {
        let held: FixtureConditionedFrequency = frequency_of(&state)?;
        assert_eq!(held.forecast()?.principal_position(), 3);
        assert_eq!(held.forecast()?.emitted_round(), NonZeroU64::MIN);
        assert_eq!(held.forecast_difference(), None);
        series[position].generation = 2;
        series[position].start = start;
        if position == 0 {
            series[position].center = 2 * DENOMINATOR;
        }
        state = refresh_event(Some(state), &series, start + 2, 3, 1.0)??;
    }
    let update: FixtureReferenceUpdate = state.observation();
    let fresh: &FixtureConditionedCombination = update.estimate().ok_or("fourth renewal")?;
    assert_eq!(
        fresh
            .operator_support()
            .ok_or("operator support")?
            .working(),
        4
    );
    assert_eq!(
        fresh.statuses(),
        [
            Contribution::OutsideWitness,
            Contribution::OutsideWitness,
            Contribution::DistanceExcluded,
            Contribution::Principal,
            Contribution::DistanceExcluded,
        ]
    );
    let status: FixtureConditionedFrequency = frequency_of(&state)?;
    assert_eq!(status.forecast()?.emitted_round().get(), 5);
    let difference: FixtureForecastDifference =
        status.forecast_difference().ok_or("missing comparison")??;
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    assert_eq!(difference.witness(0), None);
    assert_eq!(difference.witness(1), None);
    assert_eq!(difference.witness(2), Some(Renewed));
    assert_eq!(difference.witness(3), Some(Renewed));
    assert_eq!(difference.witness(4), Some(Retained));
    assert_eq!(difference.witness(5), None);
    Ok(())
}

/// Change the winning interval by renewing only the principal. A previously
/// dissenting series enters the new majority without another observation.
/// # Errors
/// Preserve collection, comparison and learning failures.
/// # Panics
/// The vote changes from A+B to A+C. Only A supplied a replacement.
fn check_retained_dissenter_joins(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};

    let a: RefreshSeries = RefreshSeries::initial(41, 0.25);
    let b: RefreshSeries = RefreshSeries::initial(17, 0.625);
    let c: RefreshSeries = RefreshSeries {
        center: 2 * DENOMINATOR,
        ..RefreshSeries::initial(23, 0.875)
    };
    let seed: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &[a, b, c],
        3,
        2,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::OneFault),
    )??;
    assert_eq!(
        seed.observation().estimate().ok_or("seed")?.statuses(),
        [
            Contribution::Principal,
            Contribution::DistanceExcluded,
            Contribution::OutsideWitness,
        ]
    );
    let moved: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        center: 2 * DENOMINATOR,
        ..a
    };
    let next: FixtureConditionedRefresh = refresh_event(Some(seed), &[moved, b, c], 5, 2, 1.0)??;
    assert_eq!(
        next.observation().estimate().ok_or("renewal")?.statuses(),
        [
            Contribution::Principal,
            Contribution::OutsideWitness,
            Contribution::DistanceExcluded,
        ]
    );
    let difference: FixtureForecastDifference = frequency_of(&next)?
        .forecast_difference()
        .ok_or("comparison")??;
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    assert_eq!(difference.witness(0), Some(Renewed));
    assert_eq!(difference.witness(1), None);
    assert_eq!(difference.witness(2), Some(Retained));
    Ok(())
}

/// A's replacement expires before B renews. The same two agreeing groups
/// outvote D in a population of three. Neither dropping D too nor skipping
/// a still-valid A is a legal comparison. B is now first in the live slice.
/// # Errors
/// Preserve the first unexpected construction or reference failure.
/// # Panics
/// Require the original ordinals, actual arrival and saved quorum.
fn check_expired_prefix(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};
    use time_core::FixturePrincipalOutcomeKind::RetainedWithoutNewEstimate;

    let a: RefreshSeries = RefreshSeries::initial(41, 0.625);
    let b: RefreshSeries = RefreshSeries::initial(17, 0.25);
    let c: RefreshSeries = RefreshSeries::initial(23, 0.875);
    let d: RefreshSeries = RefreshSeries {
        center: 4 * DENOMINATOR,
        ..RefreshSeries::initial(5, 0.75)
    };
    let first = |end: u64| -> TestResult<FixtureConditionedRefresh> {
        let seed: FixtureConditionedRefresh = refresh_with_profile(
            None,
            &[a, b, c, d],
            3,
            2,
            1.0,
            Some(profile),
            Some(FixtureOperatorFaultBudget::OneFault),
        )??;
        let fresh: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            middle_end: end,
            ..a
        };
        let state: FixtureConditionedRefresh =
            refresh_event(Some(seed), &[fresh, b, c, d], 5, 2, 1.0)??;
        assert_eq!(state.observation().kind(), RetainedWithoutNewEstimate);
        assert_eq!(state.observation().principal_position(), Some(1));
        Ok(state)
    };
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        ..b
    };
    let live: [RefreshSeries; 3] = [next, c, d];
    let state: FixtureConditionedRefresh = refresh_event(Some(first(6)?), &live, 7, 2, 1.0)??;
    for (end, views, minimum) in [(7, &live[..], 2), (6, &live[..2], 2), (6, &live[..], 3)] {
        assert_eq!(
            refresh_event(Some(first(end)?), views, 7, minimum, 1.0)?.err(),
            Some(CombineError::Catalogue)
        );
    }
    assert_eq!(
        refresh_event(Some(first(6)?), &[next, d, c], 7, 2, 1.0)?.err(),
        Some(CombineError::Changed { index: 2 })
    );
    assert_eq!(
        refresh_event(Some(first(6)?), &[b, c, d], 7, 2, 1.0)?.err(),
        Some(CombineError::Renewal { index: 1 })
    );
    let update: FixtureReferenceUpdate = state.observation();
    assert_eq!(update.updated_position(), Some(1));
    assert_eq!(update.principal_position(), Some(1));
    let estimate: &FixtureConditionedCombination = update.estimate().ok_or("B not updated")?;
    assert_eq!(estimate.principal_position(), 1);
    assert_eq!(
        estimate.operator_support().ok_or("no support")?.working(),
        3
    );
    assert_eq!(
        estimate.statuses(),
        [
            Contribution::OutsideWitness,
            Contribution::Principal,
            Contribution::DistanceExcluded,
            Contribution::OutsideWitness,
        ]
    );
    let status: FixtureConditionedFrequency = frequency_of(&state)?;
    let point: &FixtureConditionedForecast = status.forecast()?;
    assert_eq!(point.principal_position(), 1);
    assert_eq!(point.emitted_round().get(), 3);
    assert_eq!(point.newest_row().context().logical_source().get(), 17);
    assert_eq!(point.received_at(), MonotonicNs::new(7 * SECOND_NS));
    let difference: FixtureForecastDifference =
        status.forecast_difference().ok_or("missing comparison")??;
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    assert_eq!(difference.witness(0), None);
    assert_eq!(difference.witness(1), Some(Renewed));
    assert_eq!(difference.witness(2), Some(Retained));
    assert_eq!(difference.witness(3), None);
    let fresh: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 7,
        ..c
    };
    let held: FixtureConditionedRefresh =
        refresh_event(Some(state), &[next, fresh, d], 9, 2, 1.0)??;
    assert_eq!(held.observation().updated_position(), Some(2));
    assert_eq!(held.observation().principal_position(), Some(1));
    assert_eq!(held.observation().kind(), RetainedWithoutNewEstimate);
    let retained: FixtureConditionedFrequency = frequency_of(&held)?;
    assert_eq!(retained.forecast()?.received_at(), point.received_at());
    assert_eq!(retained.forecast()?.evidence_age(), horizon(2 * SECOND_NS)?);
    assert!(retained.forecast_difference().is_none());
    Ok(())
}

/// B expires and its sibling C becomes the sole representative. B can
/// displace C again only with a new association at B's own ordinal.
/// # Errors
/// Preserve the first unexpected acquisition or comparison failure.
/// # Panics
/// Inspect the actual estimate and supporter identities at both events.
fn check_expired_representative(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};
    let a: RefreshSeries = RefreshSeries::initial(49, 0.25);
    let b: RefreshSeries = RefreshSeries {
        middle_end: 4,
        ..RefreshSeries::initial(3, 0.75)
    };
    let c: RefreshSeries = RefreshSeries {
        group: b.group,
        ..RefreshSeries::initial(76, 0.625)
    };
    let restored: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        distance: 1.0 / 64.0,
        middle_end: 16,
        ..b
    };
    // Returning B competes with A at A's distance divided by 3/64.
    // A vote is restored even when the score cannot displace A.
    let rejoin = |distance: f64| -> TestResult<FixtureConditionedRefresh> {
        let seed: FixtureConditionedRefresh = refresh_with_profile(
            None,
            &[a, b, c],
            3,
            2,
            1.0,
            Some(profile),
            Some(FixtureOperatorFaultBudget::NoFaults),
        )??;
        let current: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            distance,
            ..a
        };
        let state: FixtureConditionedRefresh =
            refresh_event(Some(seed), &[current, c], 5, 2, 1.0)??;
        let promoted: FixtureForecastDifference = frequency_of(&state)?
            .forecast_difference()
            .ok_or("no sibling")??;
        assert_eq!(promoted.witness(0), Some(Renewed));
        assert_eq!(promoted.witness(1), None);
        assert_eq!(promoted.witness(2), Some(Retained));
        Ok(refresh_event(
            Some(state),
            &[current, restored, c],
            7,
            2,
            1.0,
        )??)
    };
    let tie: f64 = 30.0 / 64.0;
    for distance in [a.distance, tie] {
        let retained: FixtureConditionedRefresh = rejoin(distance)?;
        assert_eq!(retained.observation().updated_position(), Some(1));
        assert_eq!(retained.observation().principal_position(), Some(0));
        assert!(retained.observation().estimate().is_none());
        let prior: FixtureConditionedFrequency = frequency_of(&retained)?;
        assert!(prior.forecast_difference().is_none());
        assert_eq!(prior.forecast()?.emitted_round().get(), 2);
        assert_eq!(prior.forecast()?.evidence_age(), horizon(2 * SECOND_NS)?);
    }
    let returned: FixtureConditionedRefresh = rejoin(tie.next_up())?;
    let difference: FixtureForecastDifference = frequency_of(&returned)?
        .forecast_difference()
        .ok_or("no return")??;
    assert_eq!(returned.observation().principal_position(), Some(1));
    assert_eq!(difference.prior_round().get(), 2);
    assert_eq!(difference.witness(0), Some(Retained));
    assert_eq!(difference.witness(1), Some(Renewed));
    assert_eq!(difference.witness(2), None);
    Ok(())
}

/// Declare a missing label on the controlled chart, with no invented rows.
/// # Errors
/// Keep the source, operator and timing inputs independently checked.
fn absent_position(label: u64, end: u64) -> TestResult<FixtureSeriesDeclaration> {
    let id: NonZeroU64 = NonZeroU64::new(label).ok_or("gap label")?;
    let one: NonZeroU64 = NonZeroU64::MIN;
    Ok(FixtureSeriesDeclaration::new(
        DeclaredObservationContext::new(id, one, one, one, one, one),
        time_core::DeclaredOperator::new(id),
        horizon(12 * SECOND_NS)?,
        MonotonicNs::new(end),
    ))
}

/// Verify positions, working votes, model input and the original deadline
/// before returning the absent source to the measured population.
/// # Errors
/// Require the expected estimates and frequency observations.
/// # Panics
/// Detect an invented vote, a compacted ordinal or an extended cutoff.
fn check_gap_seed(initial: &FixtureConditionedRefresh, cutoff: u64) -> TestResult {
    let first: FixtureReferenceUpdate = initial.observation();
    let estimate: &FixtureConditionedCombination = first.estimate().ok_or("two live positions")?;
    assert_eq!(estimate.principal_position(), 1);
    assert_eq!(estimate.statuses().len(), 3);
    assert_eq!(estimate.statuses()[0], Contribution::OutsideWitness);
    assert_eq!(estimate.statuses()[1], Contribution::Principal);
    assert_eq!(
        estimate.operator_support().ok_or("seed support")?.working(),
        2
    );
    let status: FixtureConditionedFrequency = initial
        .frequency_at_close(MonotonicNs::new(cutoff))?
        .ok_or("seed frequency")?;
    assert_eq!(status.forecast()?.principal_position(), 1);
    assert_eq!(
        status
            .forecast()?
            .newest_row()
            .context()
            .logical_source()
            .get(),
        2
    );
    assert_eq!(
        initial.check_frequency_at_close(MonotonicNs::new(cutoff + 1)),
        Err(CombineError::Catalogue)
    );
    Ok(())
}

/// A has no timestamp, B is principal and C retains its original position.
/// A returns with ratio 0.625/(1/32+1/32) = 10. B's next update multiplies
/// that score by four. Only a retained pending A can earn the next estimate.
/// # Errors
/// Preserve projection, selection and frequency failures.
/// # Panics
/// Check ordinals, score, closure and the first two ordered updates.
fn check_initial_gap(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};
    use time_core::FixturePrincipalOutcomeKind::{ReferenceReady, RetainedWithoutNewEstimate};
    let a: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        ..RefreshSeries::initial(1, 1.0 / 32.0)
    };
    let b: RefreshSeries = RefreshSeries::initial(2, 0.625);
    let c: RefreshSeries = RefreshSeries::initial(3, 0.875);
    let cutoff: u64 = 3 * SECOND_NS;
    let seed = || -> TestResult<FixtureConditionedRefresh> {
        with_refresh_views(
            &[b, c],
            3,
            2,
            1.0,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<FixtureConditionedRefresh> {
                let settings: CombineSettings = CombineSettings::new(
                    FixturePrincipalParameters::new(1.0 / 32.0, 0.0)?,
                    FixtureCombinationParameters::new(1.0, 0.0)?,
                    1.0,
                )?
                .with_operator_support(FixtureOperatorFaultBudget::NoFaults)
                .with_frequency_profile(profile);
                Ok(agreement.begin_catalogue_refresh(
                    settings,
                    strata,
                    &[Some(absent_position(1, cutoff)?), None, None],
                )?)
            },
        )
    };
    let initial: FixtureConditionedRefresh = seed()?;
    check_gap_seed(&initial, cutoff)?;
    for refused in [
        RefreshSeries { generation: 1, ..a },
        RefreshSeries { label: 4, ..a },
        RefreshSeries { group: 2, ..a },
        RefreshSeries {
            horizon_ns: a.horizon_ns + 1,
            ..a
        },
        RefreshSeries {
            half_early: true,
            ..a
        },
    ] {
        assert_eq!(
            refresh_event(Some(seed()?), &[refused, b, c], 5, 2, 1.0)?.err(),
            Some(CombineError::Renewal { index: 0 })
        );
    }
    let pending: FixtureConditionedRefresh = refresh_event(Some(initial), &[a, b, c], 5, 2, 1.0)??;
    assert_eq!(pending.observation().updated_position(), Some(0));
    assert_eq!(pending.observation().principal_position(), Some(1));
    assert_eq!(pending.observation().kind(), RetainedWithoutNewEstimate);
    assert!(pending.observation().estimate().is_none());
    let updated: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        distance: 0.25,
        ..b
    };
    let earned: FixtureConditionedRefresh =
        refresh_event(Some(pending), &[a, updated, c], 7, 2, 1.0)??;
    assert_eq!(earned.observation().kind(), ReferenceReady);
    assert_eq!(earned.observation().principal_position(), Some(0));
    assert_eq!(earned.observation().updated_position(), Some(1));
    let status: FixtureConditionedFrequency = frequency_of(&earned)?;
    let difference: FixtureForecastDifference = status
        .forecast_difference()
        .ok_or("missing earlier forecast")??;
    assert_eq!(status.forecast()?.principal_position(), 0);
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    assert_eq!(difference.witness(0), Some(Renewed));
    assert_eq!(difference.witness(1), Some(Renewed));
    assert_eq!(difference.witness(2), Some(Retained));
    Ok(())
}

/// Reject a seed inconsistent with the original A and C measurements.
/// # Errors
/// Preserve failures on the neighboring generic, unordered API.
/// # Panics
/// Detect stale evidence, a different clock or horizon, and extra strata.
fn check_gap_seed_layout(
    a: RefreshSeries,
    c: RefreshSeries,
    settings: CombineSettings,
    extra: FixturePrincipalStratum,
    live: u64,
) -> TestResult {
    let one: NonZeroU64 = NonZeroU64::MIN;
    let two: NonZeroU64 = NonZeroU64::new(2).ok_or("gap")?;
    let gap = |clock: NonZeroU64, span: u64| -> TestResult<Option<FixtureSeriesDeclaration>> {
        Ok(Some(FixtureSeriesDeclaration::new(
            DeclaredObservationContext::new(two, one, one, clock, one, one),
            time_core::DeclaredOperator::new(two),
            horizon(span)?,
            MonotonicNs::new(live),
        )))
    };
    let gaps: [Option<FixtureSeriesDeclaration>; 3] = [None, Some(absent_position(2, live)?), None];
    with_refresh_views(
        &[a, c],
        3,
        2,
        1.0,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            for invalid in [
                [None; 3],
                [None, Some(absent_position(2, 3 * SECOND_NS - 1)?), None],
                [None, Some(absent_position(3, live)?), None],
                [gaps[1], None, None],
                [None, gap(two, 12 * SECOND_NS)?, None],
                [None, gap(one, 12 * SECOND_NS - 1)?, None],
            ] {
                assert_eq!(
                    agreement
                        .begin_catalogue_refresh(settings, strata, &invalid)
                        .err(),
                    Some(CombineError::Catalogue)
                );
            }
            let crossed: [FixturePrincipalStratum; 2] = [strata[1], strata[0]];
            let surplus: [FixturePrincipalStratum; 3] = [strata[0], extra, strata[1]];
            for invalid in [&crossed[..], &surplus[..], &strata[..1]] {
                assert_eq!(
                    agreement
                        .begin_catalogue_refresh(settings, invalid, &gaps)
                        .err(),
                    Some(CombineError::Catalogue)
                );
            }
            let both: FixtureConditionedRefresh = agreement.begin_catalogue_refresh(
                settings,
                strata,
                &[None, gaps[1], None, Some(absent_position(4, live - 1)?)],
            )?;
            both.check_frequency_at_close(MonotonicNs::new(live - 1))?;
            assert_eq!(
                both.check_frequency_at_close(MonotonicNs::new(live)),
                Err(CombineError::Catalogue)
            );
            let generic: FixtureConditionedRefresh = agreement.begin_refresh(settings, &crossed)?;
            assert_eq!(generic.observation().principal_position(), Some(0));
            Ok(())
        },
    )
}

/// A gap in the middle has no stratum. Its evidence must survive every
/// comparison before replacement, even when no model was requested.
/// # Errors
/// Require healthy neighbors from both generic and catalogue consumers.
/// # Panics
/// Refuse missing, expired, crossed and surplus declarations and strata.
fn check_gap_layout() -> TestResult {
    let a: RefreshSeries = RefreshSeries::initial(1, 0.25);
    let c: RefreshSeries = RefreshSeries::initial(3, 0.5);
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        ..a
    };
    let settings: CombineSettings = CombineSettings::new(
        FixturePrincipalParameters::new(1.0 / 32.0, 0.0)?,
        FixtureCombinationParameters::new(1.0, 0.0)?,
        1.0,
    )?;
    let live: u64 = 5 * SECOND_NS;
    let seed = |end: u64| -> TestResult<FixtureConditionedRefresh> {
        with_refresh_views(
            &[a, c],
            3,
            2,
            1.0,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult<FixtureConditionedRefresh> {
                Ok(agreement.begin_catalogue_refresh(
                    settings,
                    strata,
                    &[None, Some(absent_position(2, end)?), None],
                )?)
            },
        )
    };
    let extra: FixturePrincipalStratum =
        FixturePrincipalStratum::new(NonZeroU64::new(2).ok_or("gap")?, 2)?;
    check_gap_seed_layout(a, c, settings, extra, live)?;
    with_refresh_views(
        &[next, c],
        5,
        2,
        1.0,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let crossed: [FixturePrincipalStratum; 2] = [strata[1], strata[0]];
            let surplus: [FixturePrincipalStratum; 3] = [strata[0], extra, strata[1]];
            for invalid in [&crossed[..], &surplus[..], &strata[..1]] {
                assert_eq!(
                    seed(live)?.advance(agreement, invalid).err(),
                    Some(CombineError::Catalogue)
                );
            }
            assert_eq!(
                seed(live - 1)?.advance(agreement, strata).err(),
                Some(CombineError::Catalogue)
            );
            let renewed: FixtureConditionedRefresh = seed(live)?.advance(agreement, strata)?;
            assert_eq!(
                renewed.check_frequency_at_close(MonotonicNs::new(live - 1)),
                Err(CombineError::Frequency(
                    FixtureFrequencyError::QueryBeforeReference
                ))
            );
            assert!(
                renewed
                    .frequency_at_close(MonotonicNs::new(live))?
                    .is_none()
            );
            assert_eq!(
                renewed.check_frequency_at_close(MonotonicNs::new(live + 1)),
                Err(CombineError::Catalogue)
            );
            Ok(())
        },
    )
}

/// The updated A earns exactly ten against B before C expires. B's
/// replacement multiplies it by four. Resetting scores on a smaller
/// population loses the switch, and losing pending A loses the estimate.
/// # Errors
/// Propagate input and refresh refusals at their original step.
/// # Panics
/// Check the retained principal, earned reference and original positions.
fn check_credit_across_expiry() -> TestResult {
    use time_core::FixturePrincipalOutcomeKind::{ReferenceReady, RetainedWithoutNewEstimate};
    let a: RefreshSeries = RefreshSeries::initial(41, 0.75);
    let b: RefreshSeries = RefreshSeries::initial(17, 0.625);
    let c: RefreshSeries = RefreshSeries {
        middle_end: 6,
        ..RefreshSeries::initial(23, 0.875)
    };
    let seed: FixtureConditionedRefresh = refresh_event(None, &[a, b, c], 3, 2, 1.0)??;
    assert_eq!(seed.observation().principal_position(), Some(1));
    let first: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        distance: 1.0 / 32.0,
        ..a
    };
    let pending: FixtureConditionedRefresh = refresh_event(Some(seed), &[first, b, c], 5, 2, 1.0)??;
    assert_eq!(pending.observation().kind(), RetainedWithoutNewEstimate);
    assert_eq!(pending.observation().principal_position(), Some(1));
    let second: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        distance: 0.25,
        ..b
    };
    let received: FixtureConditionedRefresh =
        refresh_event(Some(pending), &[first, second], 7, 2, 1.0)??;
    let earned: FixtureReferenceUpdate = received.observation();
    assert_eq!(earned.updated_position(), Some(1));
    assert_eq!(earned.principal_position(), Some(0));
    assert_eq!(earned.kind(), ReferenceReady);
    let estimate: &FixtureConditionedCombination = earned.estimate().ok_or("pending A lost")?;
    assert_eq!(estimate.statuses().len(), 3);
    assert_eq!(estimate.statuses()[2], Contribution::OutsideWitness);
    Ok(())
}

/// B leads at the seed, then expires before A's replacement. A's updated
/// score is floored at one and ties C, whose earlier credit was consumed.
/// Original order favors pending A. A fresh ranking would instead pick C.
/// # Errors
/// Preserve fixture, selection and model refusals.
/// # Panics
/// Check both origins, the live vote and the earlier model's ordinal.
fn check_expired_principal(profile: FixtureFrequencyProfile) -> TestResult {
    use time_core::FixtureForecastWitness::{Renewed, Retained};
    let a: RefreshSeries = RefreshSeries::initial(41, 0.875);
    let b: RefreshSeries = RefreshSeries {
        middle_end: 4,
        ..RefreshSeries::initial(17, 0.25)
    };
    let c: RefreshSeries = RefreshSeries::initial(23, 0.625);
    let seed: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &[a, b, c],
        3,
        2,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::NoFaults),
    )??;
    assert_eq!(seed.observation().principal_position(), Some(1));
    assert_eq!(frequency_of(&seed)?.forecast()?.principal_position(), 1);
    let first: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        ..a
    };
    let independent: FixtureConditionedRefresh = refresh_event(None, &[first, c], 5, 2, 1.0)??;
    assert_eq!(independent.observation().principal_position(), Some(1));
    let advanced: FixtureConditionedRefresh = refresh_event(Some(seed), &[first, c], 5, 2, 1.0)??;
    let earned: FixtureReferenceUpdate = advanced.observation();
    assert_eq!(earned.updated_position(), Some(0));
    assert_eq!(earned.principal_position(), Some(0));
    let estimate: &FixtureConditionedCombination = earned.estimate().ok_or("missing A")?;
    assert_eq!(estimate.statuses()[1], Contribution::OutsideWitness);
    let next: FixtureConditionedFrequency = frequency_of(&advanced)?;
    let forecast: &FixtureConditionedForecast = next.forecast()?;
    assert_eq!(forecast.principal_position(), 0);
    assert_eq!(
        forecast.newest_row().context().logical_source().get(),
        a.label
    );
    assert_eq!(forecast.emitted_round().get(), 2);
    let difference: FixtureForecastDifference =
        next.forecast_difference().ok_or("missing predecessor")??;
    assert_eq!(difference.prior_round(), NonZeroU64::MIN);
    assert_eq!(difference.witness(0), Some(Renewed));
    assert_eq!(difference.witness(1), None);
    assert_eq!(difference.witness(2), Some(Retained));
    Ok(())
}

/// At t=7 the retained slope projects B to half a second below or above
/// 2^30 seconds, plus the fitted pulse. Both new records are near zero.
/// # Errors
/// Preserve unexpected setup, projection and learning failures.
/// # Panics
/// Distinguish a prior phase refusal from failed growth or a lost update.
fn check_prediction_phase_limit(profile: FixtureFrequencyProfile) -> TestResult {
    for (halves, fits) in [(7_i128, true), (5, false)] {
        let start: RefreshSeries = RefreshSeries {
            center: (DENOMINATOR << 30) - halves * (DENOMINATOR / 2),
            increment: DENOMINATOR / 2,
            ..RefreshSeries::initial(41, 0.75)
        };
        let b: RefreshSeries = RefreshSeries {
            center: start.center,
            increment: start.increment,
            ..RefreshSeries::initial(17, 0.25)
        };
        let new_a: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            ..RefreshSeries::initial(41, 0.75)
        };
        let new_b: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 5,
            ..RefreshSeries::initial(17, 0.25)
        };
        let seed: FixtureConditionedRefresh = refresh_with_profile(
            None,
            &[start, b],
            3,
            2,
            1.0,
            Some(profile),
            Some(FixtureOperatorFaultBudget::NoFaults),
        )??;
        let pending: FixtureConditionedRefresh =
            refresh_event(Some(seed), &[new_a, b], 5, 2, 1.0)??;
        assert!(pending.observation().estimate().is_none());
        let old: FixtureConditionedFrequency = pending
            .frequency_at_close(MonotonicNs::new(7 * SECOND_NS))?
            .ok_or("profile")?;
        let point: FixtureConditionedForecast = old.closing_forecast().ok_or("old model")?;
        assert_eq!(point.emitted_round(), NonZeroU64::MIN);
        assert!(point.added_growth_upper_seconds() < 5.0);
        assert_eq!(point.nominal_phase_seconds() < 1_073_741_824.0, fits);
        let last: FixtureConditionedRefresh =
            refresh_event(Some(pending), &[new_a, new_b], 7, 2, 1.0)??;
        let current: FixtureConditionedFrequency = frequency_of(&last)?;
        assert_eq!(current.forecast()?.emitted_round().get(), 3);
        let result: Result<FixtureForecastDifference, FixtureEnclosureError> =
            current.forecast_difference().ok_or("comparison")?;
        if fits {
            assert!(result?.bounds_q33().1 < 0);
        } else {
            assert_eq!(result, Err(FixtureEnclosureError::Unrepresentable));
        }
    }
    Ok(())
}

/// Prepare two accepted references with an intervening loss of agreement.
/// # Errors
/// Preserve each projection or scoring refusal independently.
/// # Panics
/// Isolate which model supplied the forecast and which earned the new support.
fn shifted_reference(
    a: RefreshSeries,
    b: RefreshSeries,
    shift: i128,
    profile: FixtureFrequencyProfile,
) -> TestResult<FixtureConditionedRefresh> {
    let seed: RefreshSeries = RefreshSeries {
        increment: DENOMINATOR / 512,
        ..b
    };
    let first: FixtureConditionedRefresh = refresh_with_profile(
        None,
        &[a, seed],
        3,
        2,
        1.0,
        Some(profile),
        Some(FixtureOperatorFaultBudget::NoFaults),
    )??;
    check_rate_initialization(&first)?;
    let initial: FixtureReferenceUpdate = first.observation();
    let original: &FixtureConditionedCombination = initial.estimate().ok_or("missing seed")?;
    assert_eq!(original.principal_position(), 1);
    assert_eq!(
        original.maximum_displacement_q33(),
        Some((5 << 30) + (1 << 23) + 1)
    );
    let center: i128 = shift * DENOMINATOR;
    let next: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        center,
        ..a
    };
    let middle: FixtureConditionedRefresh = refresh_event(Some(first), &[next, seed], 5, 2, 1.0)??;
    let pending: FixtureConditionedFrequency = frequency_of(&middle)?;
    assert!(middle.observation().estimate().is_none());
    assert_eq!(pending.forecast_difference(), None);
    assert_eq!(pending.forecast()?.emitted_round(), NonZeroU64::MIN);
    let latest: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        center,
        distance: 0.25,
        ..b
    };
    let last: FixtureConditionedRefresh = refresh_event(Some(middle), &[next, latest], 7, 2, 1.0)??;
    let update: FixtureReferenceUpdate = last.observation();
    let fresh: &FixtureConditionedCombination = update.estimate().ok_or("missing replacement")?;
    let offset: i64 = i64::try_from(shift)? << 33;
    assert_eq!(
        fresh.operator_support().ok_or("no support")?.bounds_q33(),
        Some((offset - (1 << 31), offset + (1 << 31)))
    );
    assert_eq!(frequency_of(&last)?.forecast()?.emitted_round().get(), 3);
    Ok(last)
}

/// A and its replacement may dissent independently. B and C still agree.
/// The fresh B always earns an update, but under a no-fault assumption
/// all three sources have to overlap on each side of the comparison.
/// # Errors
/// Require the original seed and the new estimate on every branch.
/// # Panics
/// Distinguish missing support from failed learning and ordinary overlap.
fn check_support_required(
    a: RefreshSeries,
    b: RefreshSeries,
    profile: FixtureFrequencyProfile,
) -> TestResult {
    let c: RefreshSeries = RefreshSeries::initial(23, 7.0 / 8.0);
    let requested: Option<FixtureOperatorFaultBudget> = Some(FixtureOperatorFaultBudget::NoFaults);
    for (budget, before, after) in [
        (None, 0, 0),
        (requested, 2, 0),
        (requested, 0, 2),
        (requested, 0, 0),
    ] {
        let seed: RefreshSeries = RefreshSeries {
            center: before * DENOMINATOR,
            ..a
        };
        let first: FixtureConditionedRefresh =
            refresh_with_profile(None, &[seed, b, c], 3, 2, 1.0, Some(profile), budget)??;
        let old: FixtureReferenceUpdate = first.observation();
        let start: &FixtureConditionedCombination = old.estimate().ok_or("initial estimate")?;
        assert_eq!(start.operator_support().is_some(), budget.is_some());
        assert_eq!(
            start.maximum_displacement_q33().is_some(),
            budget.is_some() && before == 0
        );
        let next: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 3,
            center: after * DENOMINATOR,
            ..a
        };
        let pending: FixtureConditionedRefresh =
            refresh_event(Some(first), &[next, b, c], 5, 2, 1.0)??;
        assert_eq!(
            frequency_of(&pending)?.forecast()?.emitted_round(),
            NonZeroU64::MIN
        );
        let latest: RefreshSeries = RefreshSeries {
            generation: 2,
            start: 5,
            ..b
        };
        let last: FixtureConditionedRefresh =
            refresh_event(Some(pending), &[next, latest, c], 7, 2, 1.0)??;
        let update: FixtureReferenceUpdate = last.observation();
        let new: &FixtureConditionedCombination = update.estimate().ok_or("fresh estimate")?;
        assert_eq!(new.operator_support().is_some(), budget.is_some());
        assert_eq!(
            new.maximum_displacement_q33().is_some(),
            budget.is_some() && after == 0
        );
        let status: FixtureConditionedFrequency = frequency_of(&last)?;
        assert_eq!(status.forecast()?.emitted_round().get(), 3);
        assert_eq!(
            status.forecast_difference().transpose()?.is_some(),
            budget.is_some() && before == 0 && after == 0
        );
    }
    Ok(())
}

/// Four seconds of growth at 2^28 − 1/2 s/s fit the signed Q33
/// lattice. An extra eight seconds of phase pushes the upper difference
/// beyond i64. Doubling the rate instead loses the growth enclosure.
/// # Errors
/// Preserve unexpected reference or profile failures.
/// # Panics
/// Check widening and numerical refusal without losing an earned reference.
fn check_difference_limits(a: RefreshSeries, b: RefreshSeries) -> TestResult {
    for (rate, fits) in [(268_435_456.0 - 1.5, true), (536_870_912.0, false)] {
        let profile: FixtureFrequencyProfile =
            FixtureFrequencyProfile::new(1.0, rate, 8_589_934_592.0, horizon(10 * SECOND_NS)?)?;
        let state: FixtureConditionedRefresh = shifted_reference(a, b, 8, profile)?;
        let status: FixtureConditionedFrequency = state
            .frequency_at_close(MonotonicNs::new(7 * SECOND_NS))?
            .ok_or("profile")?;
        let model: FixtureConditionedForecast = status.closing_forecast().ok_or("close")?;
        assert_eq!(model.emitted_round().get(), 3);
        let comparison: Result<FixtureForecastDifference, FixtureEnclosureError> =
            status.forecast_difference().ok_or("missing comparison")?;
        if fits {
            let (lower, upper): (i128, i128) = comparison?.bounds_q33();
            assert!(lower > i128::from(i64::MIN) && lower < 0);
            assert!(upper > i128::from(i64::MAX));
        } else {
            assert_eq!(comparison, Err(FixtureEnclosureError::Unrepresentable));
        }
    }
    Ok(())
}

/// Remove the principal from a two-of-three witness. The remaining pair
/// has already spent its credit, so agreement alone cannot emit. Then
/// update one of that pair. Also exercise outer-only contact at the seed.
/// # Errors
/// Preserve observation, comparison and receiver failures.
/// # Panics
/// Require actual credit, a real guaranteed overlap and the original index.
fn check_lost_reference() -> TestResult {
    use time_core::FixturePrincipalOutcomeKind::{ReferenceReady, Unavailable, WaitingForUpdate};
    let a: RefreshSeries = RefreshSeries::initial(41, 0.25);
    let b: RefreshSeries = RefreshSeries::initial(17, 0.5);
    let c: RefreshSeries = RefreshSeries::initial(23, 0.75);
    let shifted: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        center: 2 * DENOMINATOR,
        ..a
    };
    let fresh: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 5,
        ..b
    };
    let seed: FixtureConditionedRefresh = refresh_event(None, &[a, b, c], 3, 2, 1.0)??;
    assert_eq!(seed.observation().principal_position(), Some(0));
    assert!(seed.observation().estimate().is_some());
    let waiting: FixtureConditionedRefresh =
        refresh_event(Some(seed), &[shifted, b, c], 5, 2, 1.0)??;
    assert_eq!(waiting.observation().kind(), WaitingForUpdate);
    assert_eq!(waiting.observation().principal_position(), None);
    assert!(waiting.observation().estimate().is_none());
    let earned: FixtureReferenceUpdate =
        refresh_event(Some(waiting), &[shifted, fresh, c], 7, 2, 1.0)??.observation();
    assert_eq!(earned.kind(), ReferenceReady);
    assert_eq!(earned.principal_position(), Some(1));
    assert!(earned.estimate().is_some());

    // Radii of one tick, centers separated by slightly more than two ticks.
    // Both outer intervals include tick 1, neither inner interval includes it.
    let left: RefreshSeries = RefreshSeries {
        center: -1,
        distance: Q33_SECOND,
        ..a
    };
    let right: RefreshSeries = RefreshSeries {
        center: 2_000_000_001,
        distance: Q33_SECOND,
        ..b
    };
    let touching: FixtureConditionedRefresh = refresh_event(None, &[left, right], 3, 2, 1.0)??;
    assert_eq!(touching.observation().kind(), Unavailable);
    assert!(touching.observation().estimate().is_none());
    let moved: RefreshSeries = RefreshSeries {
        center: right.center,
        start: 3,
        generation: 2,
        ..left
    };
    let restored: FixtureReferenceUpdate =
        refresh_event(Some(touching), &[moved, right], 5, 2, 1.0)??.observation();
    assert_eq!(restored.kind(), ReferenceReady);
    assert_eq!(restored.principal_position(), Some(0));
    assert!(restored.estimate().is_some());
    Ok(())
}

/// Change one precondition per comparison. In particular, changing a
/// nonvoting input or the minimum must fail even if the winner is unchanged.
/// # Errors
/// Propagate unexpected setup failures.
/// # Panics
/// Refuse only at the selected stage and named original position.
fn check_refresh_refusals(a: RefreshSeries, b: RefreshSeries) -> TestResult {
    let fresh: RefreshSeries = RefreshSeries {
        generation: 2,
        start: 3,
        ..a
    };
    let seed = || -> TestResult<FixtureConditionedRefresh> {
        Ok(refresh_event(None, &[a, b], 3, 2, 1.0)??)
    };
    let longer: RefreshSeries = RefreshSeries { rows: 4, ..b };
    assert_eq!(
        refresh_event(None, &[a, longer], 4, 2, 1.0)?.err(),
        Some(CombineError::Series { index: 1 })
    );
    assert_eq!(
        refresh_event(Some(seed()?), &[fresh, longer], 5, 2, 1.0)?.err(),
        Some(CombineError::Series { index: 1 })
    );
    for old in [
        a,
        RefreshSeries { generation: 2, ..a },
        RefreshSeries { start: 3, ..a },
        RefreshSeries {
            half_early: true,
            ..fresh
        },
        RefreshSeries { label: 23, ..fresh },
        RefreshSeries { group: 23, ..fresh },
        RefreshSeries {
            horizon_ns: fresh.horizon_ns + 1,
            ..fresh
        },
    ] {
        assert_eq!(
            refresh_event(Some(seed()?), &[old, b], 5, 2, 1.0)?.err(),
            Some(CombineError::Renewal { index: 0 })
        );
    }
    for other in [
        RefreshSeries {
            middle_end: 15,
            ..b
        },
        RefreshSeries { center: 1, ..b },
        RefreshSeries { group: 32, ..b },
        RefreshSeries {
            precision: b.precision.next_up(),
            ..b
        },
        RefreshSeries {
            horizon_ns: b.horizon_ns + 1,
            ..b
        },
        RefreshSeries {
            distance: b.distance.next_up(),
            ..b
        },
        RefreshSeries { growth: -0.0, ..b },
        RefreshSeries {
            generation: 2,
            start: 3,
            ..b
        },
    ] {
        assert_eq!(
            refresh_event(Some(seed()?), &[fresh, other], 5, 2, 1.0)?.err(),
            Some(CombineError::Changed { index: 1 })
        );
    }
    let altered: RefreshSeries = RefreshSeries { stratum: 3, ..b };
    assert_eq!(
        refresh_event(Some(seed()?), &[fresh, altered], 5, 2, 1.0)?.err(),
        Some(CombineError::Principal(
            FixturePrincipalError::StratumWithoutObservation { index: 1 }
        ))
    );
    assert_eq!(
        refresh_event(Some(seed()?), &[fresh, b], 5, 2, 1.0_f64.next_up())?.err(),
        Some(CombineError::Catalogue)
    );
    check_refresh_roster(a, b, fresh)
}

/// Keep the original threshold and every position, including nonvoters.
/// # Errors
/// Preserve any unexpected fit, projection, comparison or seed failure.
/// # Panics
/// The exact refusal must identify the altered roster or sibling.
fn check_refresh_roster(a: RefreshSeries, b: RefreshSeries, fresh: RefreshSeries) -> TestResult {
    let pair: FixtureConditionedRefresh = refresh_event(None, &[a, b], 3, 2, 1.0)??;
    let c: RefreshSeries = RefreshSeries::initial(32, 0.5);
    let d: RefreshSeries = RefreshSeries::initial(44, 0.5);
    let four: FixtureConditionedRefresh = refresh_event(None, &[a, b, c, d], 3, 2, 1.0)??;
    // Both thresholds require three. The user's setting still changed.
    assert_eq!(
        refresh_event(Some(four), &[fresh, b, c, d], 5, 3, 1.0)?.err(),
        Some(CombineError::Catalogue)
    );
    assert_eq!(
        refresh_event(Some(pair), &[fresh, b, c], 5, 2, 1.0)?.err(),
        Some(CombineError::Catalogue)
    );
    let sibling: RefreshSeries = RefreshSeries {
        group: a.group,
        ..c
    };
    let three: FixtureConditionedRefresh = refresh_event(None, &[a, b, sibling], 3, 2, 1.0)??;
    let replaced: RefreshSeries = RefreshSeries {
        middle_end: 15,
        ..sibling
    };
    assert_eq!(
        refresh_event(Some(three), &[fresh, b, replaced], 5, 2, 1.0)?.err(),
        Some(CombineError::Changed { index: 2 })
    );
    Ok(())
}

/// Supply complete, independently named metadata even on a non-decision.
/// # Errors
/// Propagate invalid checked inputs or an unexpected arithmetic refusal.
/// # Panics
/// A subset with a better intersection must never yield a principal.
fn check_no_principal(result: &FixtureConditionedAgreement<'_, '_>, labels: &[u64]) -> TestResult {
    use FixturePositionRole::{ComparedOnly, ExpiredAtProjection};
    let mut strata: Vec<FixturePrincipalStratum> = Vec::with_capacity(labels.len());
    for &label in labels {
        strata.push(FixturePrincipalStratum::new(
            NonZeroU64::new(label).ok_or("label")?,
            2,
        )?);
    }
    assert!(
        result
            .initial_principal(FixturePrincipalParameters::new(1.0, 1.0)?, &strata)?
            .is_none()
    );
    assert!(
        result
            .initial_combination(settings(1.0, 1.0, 1.0)?, &strata)?
            .is_none()
    );
    // These four consecutive catalogue labels have no witness. That outcome
    // must still distinguish a missing last position from a missing first one.
    if labels == [1, 2, 3, 4] {
        let parameters: CombineSettings = settings(1.0, 1.0, 1.0)?;
        let mut roles: [FixturePositionRole; 5] = [ComparedOnly; 5];
        roles[4] = ExpiredAtProjection;
        assert!(
            result
                .initial_catalogue_combination(parameters, &strata, &roles)?
                .is_none()
        );
        roles.swap(0, 4);
        assert_eq!(
            result
                .initial_catalogue_combination(parameters, &strata, &roles)
                .err(),
            Some(CombineError::Catalogue)
        );
        roles.swap(0, 4);
        strata.swap(1, 2);
        assert_eq!(
            result
                .initial_catalogue_combination(parameters, &strata, &roles)
                .err(),
            Some(CombineError::Catalogue)
        );
    }
    Ok(())
}

/// Place the two live sources at catalogue positions two and four.
/// # Errors
/// Preserve any failed setup, ranking or reduction, including a missing result.
/// # Panics
/// Require the original principal, contributor and moments even at full width.
/// A change of ordinal, role or live population must fail before publication.
fn check_catalogue_positions(at: MonotonicNs, limit: MonotonicDurationNs) -> TestResult {
    use Contribution::{Contributor, OutsideWitness, Principal};
    use FixturePositionRole::{ExpiredAtProjection as Expired, OuterSupporter as Voter, Sibling};
    const U: i128 = DENOMINATOR / 1024;
    with_agreement(
        &[
            (2, [U, -2 * U, U], 1.0, 7),
            (4, [-15 * U, -11 * U, 5 * U], 2.0, 2),
        ],
        at,
        limit,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let parameters: CombineSettings = settings(1.0, 1.0, 5.0 * PULSE_SECONDS)?;
            let dense: FixtureConditionedCombination = agreement
                .initial_combination(parameters, strata)?
                .ok_or("missing two-source estimate")?;
            assert_eq!(dense.statuses(), [Contributor, Principal]);
            assert_eq!(dense.principal_position(), 1);
            let mut roles: [FixturePositionRole; 17] = [Expired; 17];
            roles[1] = Voter;
            roles[3] = Voter;
            // The dense API accepts a label-keyed set. The catalogue also
            // requires the terminal strata in original live order.
            let reversed: [FixturePrincipalStratum; 2] = [strata[1], strata[0]];
            assert_eq!(
                agreement.initial_combination(parameters, &reversed)?,
                Some(dense)
            );
            assert_eq!(
                agreement
                    .initial_catalogue_combination(parameters, &reversed, &roles[..4])
                    .err(),
                Some(CombineError::Catalogue)
            );
            for invalid in [
                &[Voter, Expired, Expired, Voter][..], // Same live roles, wrong ordinal.
                &[Expired, Sibling, Expired, Voter],
                &[Expired, Voter, Expired, Expired],
                &[Expired, Voter, Expired, Voter, Voter],
                &roles[..],
            ] {
                assert_eq!(
                    agreement
                        .initial_catalogue_combination(parameters, strata, invalid)
                        .err(),
                    Some(CombineError::Catalogue)
                );
            }
            assert_eq!(
                agreement
                    .initial_catalogue_combination(parameters, &strata[..1], &roles[..4])
                    .err(),
                Some(CombineError::Principal(
                    FixturePrincipalError::MetadataCountMismatch
                ))
            );
            let mut expected: [Contribution; 16] = [OutsideWitness; 16];
            expected[1] = Contributor;
            expected[3] = Principal;
            for width in [4, 16] {
                let mapped: FixtureConditionedCombination = agreement
                    .initial_catalogue_combination(parameters, strata, &roles[..width])?
                    .ok_or("missing catalogue estimate")?;
                assert_eq!(mapped.principal_position(), 3);
                assert_eq!(mapped.statuses(), &expected[..width]);
                assert_eq!(
                    mapped.phase_seconds().to_bits(),
                    dense.phase_seconds().to_bits()
                );
                assert_eq!(
                    mapped.phase_rate_seconds_per_second().to_bits(),
                    dense.phase_rate_seconds_per_second().to_bits()
                );
            }
            Ok(())
        },
    )
}

/// Keep four ordinary rows and two very low-weight observations in one fit.
/// The six-row minimum prevents a different suffix from replacing the input.
/// # Errors
/// Propagate admission failures or an absent final row.
fn tiny_rate_source(
    label: NonZeroU64,
    distance: f64,
    sparse: f64,
) -> TestResult<(FixtureConditionedSource, ExactObservationRow)> {
    let fixed: NonZeroU64 = NonZeroU64::MIN;
    let chart: DeclaredObservationContext =
        DeclaredObservationContext::new(label, fixed, label, fixed, fixed, label);
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(chart, 6)?;
    let through: MonotonicNs = MonotonicNs::new(9 * SECOND_NS);
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(distance, 0.0, 0.0)?;
    let mut original: Option<ExactObservationRow> = None;
    for (second, multiple) in [
        (1_u64, 1_i128),
        (2, -2),
        (3, 1),
        (4, 527),
        (5, -287),
        (7, 0),
    ] {
        let received: MonotonicNs = MonotonicNs::new(second * SECOND_NS);
        let span: f64 = if matches!(second, 4 | 5) { sparse } else { 1.0 };
        let row: ExactObservationRow = ExactObservationRow::new(
            chart,
            NonZeroU64::new(second).ok_or("serial")?,
            second * SECOND_NS,
            false,
            multiple * (DENOMINATOR >> 30),
            span,
        )?;
        source.append(row, 1.0, received, through, received, terms)?;
        original = Some(row);
    }
    Ok((source, original.ok_or("no final row")?))
}

/// A one-second projection exposes the original rate as its phase correction.
/// At age zero only the rate is subnormal. The fit accepts both representations.
/// # Errors
/// Propagate a failed premise or a missing successful estimate.
/// # Panics
/// Distinguish the phase-input check from the later weighted-rate operation.
fn check_tiny_correction(limit: MonotonicDurationNs) -> TestResult {
    use time_core::{
        ArithmeticIssue, ArithmeticOperation, ArithmeticStage, FitError, FixtureCombinationStep,
    };
    let a: NonZeroU64 = NonZeroU64::MIN;
    let b: NonZeroU64 = NonZeroU64::new(2).ok_or("source")?;
    let strata: [FixturePrincipalStratum; 2] = [
        FixturePrincipalStratum::new(a, 2)?,
        FixturePrincipalStratum::new(b, 2)?,
    ];
    let settings: CombineSettings = settings(0.0, 1.0, 1.0)?;
    // 2^498 and 2^500 as peer distances give the two checked point patterns
    // below. They describe the binary64 inputs to the consumer, not error bounds.
    for (sparse, expected) in [
        (f64::from_bits(1521 << 52), -f64::MIN_POSITIVE),
        (f64::from_bits(1523 << 52), -f64::from_bits(1 << 48)),
    ] {
        let (first, left): (FixtureConditionedSource, ExactObservationRow) =
            tiny_rate_source(a, 1.0, sparse)?;
        let (second, right): (FixtureConditionedSource, ExactObservationRow) =
            tiny_rate_source(b, 3.0, sparse)?;
        for age in [1_u64, 0] {
            let at: MonotonicNs = MonotonicNs::new((7 + age) * SECOND_NS);
            let views: [FixtureConditionedView<'_>; 2] = [
                first.project_latest(&left, at, limit)?,
                second.project_latest(&right, at, limit)?,
            ];
            let agreement: FixtureConditionedAgreement<'_, '_> =
                compare_conditioned(&views, at, ConfiguredQuorum::new(2)?)?;
            assert!(agreement.guaranteed_overlap_q33().is_some());
            let fit: &ConditionedProjection<'_> = views[0].fit();
            assert_eq!(
                fit.report().frequency_ratio().value().to_bits(),
                expected.to_bits()
            );
            let correction: f64 = fit.phase_correction_seconds().value();
            if age == 0 {
                assert_eq!(correction.abs().to_bits(), 0);
            } else {
                assert_eq!(correction.to_bits(), expected.to_bits());
            }
            let outcome: Result<Option<FixtureConditionedCombination>, CombineError> =
                agreement.initial_combination(settings, &strata);
            if expected.is_normal() {
                let value: FixtureConditionedCombination = outcome?.ok_or("missing combination")?;
                assert_eq!(
                    value.statuses(),
                    [Contribution::Principal, Contribution::DistanceExcluded]
                );
            } else if age == 0 {
                assert_eq!(
                    outcome.err(),
                    Some(CombineError::Reduction(
                        FixtureCombinationError::Arithmetic {
                            step: FixtureCombinationStep::WeightedRate,
                            source: FitError::Arithmetic {
                                stage: ArithmeticStage::Combination,
                                operation: ArithmeticOperation::Multiply,
                                issue: ArithmeticIssue::Subnormal
                            },
                        }
                    ))
                );
            } else {
                assert_eq!(
                    outcome.err(),
                    Some(CombineError::PhaseCorrection {
                        issue: ArithmeticIssue::Subnormal
                    })
                );
            }
        }
    }
    Ok(())
}

/// Independent common units for the three-observation combination cases.
const PULSE_SECONDS: f64 = 1.0 / 1024.0;

/// Exercise checked parameter admission with a one-second reselect distance.
/// # Errors
/// Return the actual refusal of any supplied decision parameter.
fn settings(penalty: f64, limit: f64, skew: f64) -> TestResult<CombineSettings> {
    Ok(CombineSettings::new(
        FixturePrincipalParameters::new(1.0, penalty)?,
        FixtureCombinationParameters::new(limit, 0.0)?,
        skew,
    )?)
}

/// Project genuine histories, preserving the input order even for reversed labels.
/// # Errors
/// Propagate unexpected construction, fit, agreement or control failures.
fn with_agreement(
    sources: &[(u64, [i128; 3], f64, u8)],
    at: MonotonicNs,
    limit: MonotonicDurationNs,
    check: impl FnOnce(&FixtureConditionedAgreement<'_, '_>, &[FixturePrincipalStratum]) -> TestResult,
) -> TestResult {
    let mut original: Vec<(FixtureConditionedSource, ExactObservationRow)> = Vec::new();
    let mut strata: Vec<FixturePrincipalStratum> = Vec::new();
    for &(label, phases, distance, stratum) in sources {
        original.push(agreement_source(
            label,
            [1; 3],
            phases,
            FixtureProjectionTerms::new(distance, 0.0, 0.0)?,
            false,
        )?);
        strata.push(FixturePrincipalStratum::new(
            NonZeroU64::new(label).ok_or("label")?,
            stratum,
        )?);
    }
    let mut views: Vec<FixtureConditionedView<'_>> = Vec::new();
    for (source, row) in &original {
        views.push(source.project_latest(row, at, limit)?);
    }
    let agreement: FixtureConditionedAgreement<'_, '_> =
        compare_conditioned(&views, at, ConfiguredQuorum::new(2)?)?;
    check(&agreement, &strata)
}

/// Check the point independently of its published error. Adjacent binary64
/// neighbors enclose each non-exact rational. Round the required gap outward.
/// # Panics
/// Reject vacuous error bars or an inaccurate mean even when the other passes.
fn check_mean(point: f64, error: f64, [lo, hi]: [f64; 2], tolerance: f64) {
    let difference: f64 = (point - lo).abs().max((point - hi).abs());
    assert!(difference <= tolerance, "combined point");
    let gap: f64 = if difference == 0.0 {
        0.0
    } else {
        difference.next_up()
    };
    assert!(
        error >= gap && error <= 1.0 / 68_719_476_736.0,
        "mean error enclosure"
    );
}

/// Confirm the two weight ratios on the actual projected sources.
/// # Errors
/// Refuse an unexpected population.
/// # Panics
/// A changed distance, dispersion, growth rate or SD ratio invalidates the oracle.
fn check_weight_inputs(agreement: &FixtureConditionedAgreement<'_, '_>) -> TestResult {
    let [first, second] = agreement.views() else {
        return Err("expected two views".into());
    };
    assert_eq!(
        first.terms().half_delay_seconds().to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        second.terms().half_delay_seconds().to_bits(),
        2.0_f64.to_bits()
    );
    let first_sd: f64 = first.fit().report().rate_standard_error().value();
    assert!(first_sd > 0.0);
    assert_eq!(
        (first_sd * 2.0).to_bits(),
        second
            .fit()
            .report()
            .rate_standard_error()
            .value()
            .to_bits()
    );
    for view in agreement.views() {
        assert_eq!(view.terms().dispersion_seconds().to_bits(), 0);
        assert_eq!(view.terms().skew_seconds_per_second().to_bits(), 0);
    }
    Ok(())
}

/// Compare a fitted phase with support displaced to either side of it.
/// Residuals (-1, 2, -1) are orthogonal to both fit columns. The fitted
/// value is the constant term, while both raw intervals use the last row.
/// # Errors
/// Propagate unexpected construction and calculation failures.
/// # Panics
/// Require exact outer ticks, the requested budget and both metadata gates.
fn check_displacement(at: MonotonicNs, horizon: MonotonicDurationNs) -> TestResult {
    use time_core::{
        DeclaredOperator,
        FixtureOperatorFaultBudget::{NoFaults, OneFault},
    };
    const U: i128 = DENOMINATOR / 1024;
    const TICKS: u64 = 1 << 23;
    let ceiling: FixtureRootDistanceLimit = FixtureRootDistanceLimit::new(1.0)?;
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let base: CombineSettings = settings(0.0, 1.0, 1.0)?;
    let first: NonZeroU64 = NonZeroU64::MIN;
    let second: NonZeroU64 = NonZeroU64::new(2).ok_or("second")?;
    let strata: [FixturePrincipalStratum; 2] = [
        FixturePrincipalStratum::new(first, 2)?,
        FixturePrincipalStratum::new(second, 2)?,
    ];
    for sign in [-1_i128, 1] {
        // The last pair fits on the signed lattice even when its fitted
        // center is beyond that lattice by one eighth of a pulse.
        for center in [U, 0, (DENOMINATOR << 30) + U / 8] {
            let phases: [i128; 3] = [-U, 2 * U, -U].map(|r: i128| -> i128 { sign * (center + r) });
            let (a, row_a): (FixtureConditionedSource, ExactObservationRow) = agreement_source(
                1,
                [1; 3],
                phases,
                FixtureProjectionTerms::new(PULSE_SECONDS / 2.0, 0.0, 0.0)?,
                false,
            )?;
            let (b, row_b): (FixtureConditionedSource, ExactObservationRow) = agreement_source(
                2,
                [1; 3],
                phases,
                FixtureProjectionTerms::new(PULSE_SECONDS / 4.0, 0.0, 0.0)?,
                false,
            )?;
            let views: [FixtureConditionedView<'_>; 2] = [
                a.project_latest(&row_a, at, horizon)?,
                b.project_latest(&row_b, at, horizon)?,
            ];
            let request: CombineSettings = base.with_operator_support(NoFaults);
            let missing: CombineError = CombineError::Support(FixtureConditionedError::Quorum(
                QuorumError::PopulationUnknown,
            ));
            assert_eq!(
                ceiling
                    .compare(&views, at, quorum)?
                    .initial_combination(request, &strata),
                Err(missing)
            );
            assert_eq!(
                format!("{missing:?}"),
                "conditioned operator support refused"
            );
            let [left, right]: [FixtureConditionedView<'_>; 2] = views;
            let grouped: [FixtureConditionedView<'_>; 2] = [
                left.for_operator(DeclaredOperator::new(first)),
                right.for_operator(DeclaredOperator::new(second)),
            ];
            assert_eq!(
                compare_conditioned(&grouped, at, quorum)?.initial_combination(request, &strata),
                Err(CombineError::Support(
                    FixtureConditionedError::InvalidDistanceLimit
                ))
            );
            let agreement: FixtureConditionedAgreement<'_, '_> =
                ceiling.compare(&grouped, at, quorum)?;
            let plain: FixtureConditionedCombination = agreement
                .initial_combination(base, &strata)?
                .ok_or("missing estimate")?;
            assert!(
                plain.operator_support().is_none() && plain.maximum_displacement_q33().is_none()
            );
            if center > U {
                assert!(plain.phase_seconds().abs() > 1_073_741_824.0);
                let refusal: CombineError =
                    CombineError::Displacement(FixtureEnclosureError::Unrepresentable);
                assert_eq!(
                    agreement.initial_combination(request, &strata),
                    Err(refusal)
                );
                assert_eq!(format!("{refusal:?}"), "conditioned displacement refused");
                assert!(refusal.source().is_some());
            } else {
                check_displacement_ticks(
                    &agreement,
                    &strata,
                    plain,
                    sign,
                    center,
                    [(NoFaults, TICKS / 4), (OneFault, TICKS / 2)],
                )?;
            }
            assert_eq!(agreement.initial_combination(base, &strata)?, Some(plain));
            agreement.check_closing_time(at)?;
        }
    }
    Ok(())
}

/// Verify that the exact lattice target has sub-tick but positive
/// roundoff on each side. The furthest endpoint needs one extra tick.
/// # Errors
/// Propagate a refused estimate or missing retained support.
/// # Panics
/// Detect a dropped edge, ignored bound, changed reduction or stale assumption.
fn check_displacement_ticks(
    agreement: &FixtureConditionedAgreement<'_, '_>,
    strata: &[FixturePrincipalStratum],
    plain: FixtureConditionedCombination,
    sign: i128,
    center: i128,
    cases: [(FixtureOperatorFaultBudget, u64); 2],
) -> TestResult {
    let expected: f64 = f64::from(i32::try_from(sign * center / 1_000_000_000)?) * Q33_SECOND;
    let error: f64 = plain.phase_roundoff_seconds();
    let difference: f64 = (plain.phase_seconds() - expected).abs();
    assert!(difference < error && error < Q33_SECOND / 2.0);
    let offset: i64 = i64::try_from(sign * (center - DENOMINATOR / 1024) / 1_000_000_000)?;
    let mut previous: FixtureConditionedCombination = plain;
    for (budget, radius) in cases {
        let parameters: CombineSettings = settings(0.0, 1.0, 1.0)?.with_operator_support(budget);
        let value: FixtureConditionedCombination = agreement
            .initial_combination(parameters, strata)?
            .ok_or("missing conditional phase")?;
        let support: FixtureOperatorSupport = value.operator_support().ok_or("missing support")?;
        let width: i64 = i64::try_from(radius)?;
        assert_eq!(support.budget(), budget);
        assert_eq!(support.working(), 2);
        assert_eq!(support.bounds_q33(), Some((offset - width, offset + width)));
        assert_eq!(
            value.maximum_displacement_q33(),
            Some((1_u64 << 23) + radius + 1)
        );
        assert_ne!(value, previous);
        assert_eq!(value.statuses(), plain.statuses());
        assert_eq!(
            value.phase_seconds().to_bits(),
            plain.phase_seconds().to_bits()
        );
        assert_eq!(value.phase_roundoff_seconds().to_bits(), error.to_bits());
        assert_eq!(format!("{value:?}"), "FixtureConditionedCombination { .. }");
        assert_eq!(
            agreement.initial_combination(parameters, strata)?,
            Some(value)
        );
        previous = value;
    }
    Ok(())
}

/// With x = -2,-1,0 the residual [d,-2d,d] is orthogonal to both columns.
/// Thus rate variance is 3d² and phase variance at age t is (2+3(t+1)²)d².
/// B has twice A's residual scale. Phase weights are 2:1, rate weights 4:1.
/// # Errors
/// Propagate missing common ticks, setup and unexpected numerical refusals.
/// # Panics
/// Require independent phase/rate enclosures and all three statistical outputs.
fn check_combination(limit: MonotonicDurationNs) -> TestResult {
    const U: i128 = DENOMINATOR / 1024;
    let skew: f64 = 5.0 * PULSE_SECONDS;
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let later: MonotonicNs = MonotonicNs::new(4 * SECOND_NS);
    // 13/3072 is above its nearest float. 1/D is below its nearest float.
    let aged: f64 = f64::from_bits(0x3f71_5555_5555_5555);
    let tick: f64 = f64::from_bits(0x3c01_2e0b_e826_d695);
    for (instant, sign, interval, variances) in [
        (at, 0_i128, [PULSE_SECONDS; 2], [13.0_f64, 16.0]),
        (later, 0, [aged, aged.next_up()], [253.0 / 3.0, 422.0 / 3.0]),
        (later, 1, [tick.next_down(), tick], [103.0, 178.0]),
        (later, -1, [-tick, -tick.next_down()], [103.0, 178.0]),
    ] {
        let (a, b): ([i128; 3], [i128; 3]) = if sign == 0 {
            ([U, -2 * U, U], [-15 * U, -11 * U, 5 * U])
        } else {
            // At age one, -5u and +10u cancel in the phase mean, leaving
            // only the signed 1/D shift. Rates -2u and 8u cancel separately.
            (
                [2 * U + 1, -3 * U + 1, -2 * U + 1].map(|n: i128| -> i128 { sign * n }),
                [-12 * U + 1, -10 * U + 1, 4 * U + 1].map(|n: i128| -> i128 { sign * n }),
            )
        };
        with_agreement(
            &[(41, a, 1.0, 7), (17, b, 2.0, 2)],
            instant,
            limit,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult {
                check_weight_inputs(agreement)?;
                let tolerance: f64 = 4.0 * f64::EPSILON;
                for (index, variance) in variances.into_iter().enumerate() {
                    let parameters: CombineSettings =
                        settings(if index == 0 { 0.0 } else { 1.0 }, 1.0, skew)?;
                    let estimate: FixtureConditionedCombination = agreement
                        .initial_combination(parameters, strata)?
                        .ok_or("missing combination")?;
                    assert_eq!(estimate.principal_position(), index);
                    let mut expected: [Contribution; 2] = [Contribution::Contributor; 2];
                    expected[index] = Contribution::Principal;
                    assert_eq!(estimate.statuses(), expected);
                    check_mean(
                        estimate.phase_seconds(),
                        estimate.phase_roundoff_seconds(),
                        interval,
                        tolerance,
                    );
                    let rate: f64 = if sign == 0 { 2.0 * PULSE_SECONDS } else { 0.0 };
                    check_mean(
                        estimate.phase_rate_seconds_per_second(),
                        estimate.rate_roundoff_seconds_per_second(),
                        [rate; 2],
                        tolerance,
                    );
                    for (value, target) in [
                        (
                            estimate.phase_standard_deviation_seconds(),
                            variance.sqrt() * PULSE_SECONDS,
                        ),
                        (
                            estimate.rate_standard_deviation_seconds_per_second(),
                            (12.0_f64 / 5.0).sqrt() * PULSE_SECONDS,
                        ),
                        (
                            estimate.tracking_skew_seconds_per_second(),
                            skew / 2.0_f64.sqrt(),
                        ),
                    ] {
                        assert!(
                            (value - target).abs() <= tolerance,
                            "combined statistical value"
                        );
                    }
                    assert_eq!(
                        agreement.initial_combination(parameters, strata)?,
                        Some(estimate)
                    );
                }
                if instant == at {
                    check_compatibility(agreement, strata, skew)?;
                }
                Ok(())
            },
        )?;
    }
    check_reduction_order(at, limit)
}

/// Move only one threshold a step below the admitted equality at a time.
/// # Errors
/// Propagate unexpected construction, filtering and result failures.
/// # Panics
/// Require the first reached operation and the original two-member quorum.
fn check_compatibility(
    agreement: &FixtureConditionedAgreement<'_, '_>,
    strata: &[FixturePrincipalStratum],
    skew: f64,
) -> TestResult {
    let above: f64 = f64::MAX;
    for (factor, assertion, why) in [
        (1.0_f64.next_down(), skew, Contribution::DistanceExcluded),
        (1.0, skew.next_down(), Contribution::RateExcluded),
    ] {
        let estimate: FixtureConditionedCombination = agreement
            .initial_combination(settings(0.0, factor, assertion)?, strata)?
            .ok_or("filtered witness")?;
        assert_eq!(estimate.statuses(), [Contribution::Principal, why]);
        assert!(estimate.phase_seconds().abs() <= 4.0 * f64::EPSILON);
        assert!(estimate.phase_rate_seconds_per_second().abs() <= 4.0 * f64::EPSILON);
        assert!(
            (estimate.tracking_skew_seconds_per_second() - assertion).abs() <= 4.0 * f64::EPSILON
        );
    }
    for (factor, expected) in [
        (above, FixtureCombinationLifecycleStep::DistanceLimit),
        (1.0, FixtureCombinationLifecycleStep::SkewSum),
    ] {
        assert!(matches!(
            agreement.initial_combination(settings(0.0, factor, above)?, strata),
            Err(CombineError::Compatibility { step, .. }) if step == expected
        ));
    }
    // A distant second source cannot trigger the skew addition. The principal's
    // own squared skew still has to be representable, even with one contributor.
    assert!(matches!(
        agreement.initial_combination(settings(0.0, 1.0_f64.next_down(), above)?, strata),
        Err(CombineError::Reduction(
            FixtureCombinationError::Arithmetic {
                step: time_core::FixtureCombinationStep::TrackingSkewVariance,
                ..
            }
        ))
    ));
    for bad in [-1.0, f64::from_bits(1), f64::INFINITY, f64::NAN] {
        assert!(matches!(
            CombineSettings::new(
                FixturePrincipalParameters::new(1.0, 0.0)?,
                FixtureCombinationParameters::new(1.0, 0.0)?,
                bad
            ),
            Err(time_core::FixtureTrackingProjectionError::InvalidScalar {
                field: time_core::FixtureTrackingField::TrackingSkew,
                ..
            })
        ));
    }
    for zero in [-0.0, 0.0] {
        let assertion: CombineSettings = CombineSettings::new(
            FixturePrincipalParameters::new(1.0, 0.0)?,
            FixtureCombinationParameters::new(1.0, 10.0 * PULSE_SECONDS)?,
            zero,
        )?;
        assert_eq!(
            agreement.initial_combination(assertion, strata).err(),
            Some(CombineError::Reduction(
                FixtureCombinationError::ZeroDenominator {
                    index: 0,
                    field: FixtureCombinationDenominatorField::TrackingSkew,
                }
            ))
        );
    }
    Ok(())
}

/// Cancellation depends on the original witness order even when all weights
/// match. Label order gives (+0.5 - 0.5 + 2/D)/3, roster order loses 2/D.
/// # Errors
/// Propagate fixture, projection and unexpected arithmetic errors.
/// # Panics
/// Require the positive tiny term and the first original divisor refusal.
fn check_reduction_order(at: MonotonicNs, limit: MonotonicDurationNs) -> TestResult {
    const U: i128 = DENOMINATOR / 1024;
    let positive: [i128; 3] = [U, -2 * U, U].map(|n: i128| -> i128 { n + DENOMINATOR / 2 });
    let negative: [i128; 3] = positive.map(|n: i128| -> i128 { -n });
    let inputs: [(u64, [i128; 3], f64, u8); 3] = [
        (1, positive, 1.0, 2),
        (3, [3, 0, 3], 1.0, 2),
        (2, negative, 1.0, 2),
    ];
    with_agreement(
        &inputs,
        at,
        limit,
        |agreement: &FixtureConditionedAgreement<'_, '_>,
         strata: &[FixturePrincipalStratum]|
         -> TestResult {
            let estimate: FixtureConditionedCombination = agreement
                .initial_combination(settings(0.0, 1.0, 1.0)?, strata)?
                .ok_or("missing three-way combination")?;
            let floor: f64 = f64::from_bits(0x3bf6_e80f_e033_c8c6);
            assert!(estimate.phase_seconds() > 0.0);
            check_mean(
                estimate.phase_seconds(),
                estimate.phase_roundoff_seconds(),
                [floor, floor.next_up()],
                2.0_f64.powi(-100),
            );
            Ok(())
        },
    )?;

    // A zero-distance anchor is an exact Q33 tick. First encounter the flat
    // fit by label, reverse labels, then exclude the earlier positive-distance
    // source. The sole remaining flat principal still has witness ordinal one.
    let curved: [i128; 3] = [U, -2 * U, U];
    for (pair, factor, index, field) in [
        (
            [(2, curved, 0.0, 2), (1, [0; 3], 1.0, 2)],
            1.0,
            0,
            FixtureCombinationDenominatorField::RateStandardDeviation,
        ),
        (
            [(1, curved, 0.0, 2), (2, [0; 3], 1.0, 2)],
            1.0,
            0,
            FixtureCombinationDenominatorField::RootDistance,
        ),
        (
            [(2, [0; 3], 1.0, 2), (1, curved, 2.0, 2)],
            0.5,
            1,
            FixtureCombinationDenominatorField::RateStandardDeviation,
        ),
    ] {
        with_agreement(
            &pair,
            at,
            limit,
            |agreement: &FixtureConditionedAgreement<'_, '_>,
             strata: &[FixturePrincipalStratum]|
             -> TestResult {
                assert_eq!(
                    agreement
                        .initial_combination(settings(0.0, factor, 1.0)?, strata)
                        .err(),
                    Some(CombineError::Reduction(
                        FixtureCombinationError::ZeroDenominator { index, field }
                    ))
                );
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Compare independent score denominators on flat, simultaneous histories.
/// # Errors
/// Propagate unexpected checked construction, scoring or identity failures.
/// # Panics
/// Roster order breaks ties. Both distance and penalty must change the winner.
fn check_initial_principal(at: MonotonicNs, limit: MonotonicDurationNs) -> TestResult {
    let a: FixturePrincipalStratum =
        FixturePrincipalStratum::new(NonZeroU64::new(41).ok_or("a")?, 7)?;
    let b: FixturePrincipalStratum =
        FixturePrincipalStratum::new(NonZeroU64::new(17).ok_or("b")?, 2)?;
    let other: FixturePrincipalStratum = FixturePrincipalStratum::new(NonZeroU64::MIN, 1)?;
    let plain: FixturePrincipalParameters = FixturePrincipalParameters::new(1.0, 0.0)?;
    let weighted: FixturePrincipalParameters = FixturePrincipalParameters::new(1.0, 1.0)?;
    let first_terms: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0, 0.0, 0.0)?;
    let second_terms: FixtureProjectionTerms = FixtureProjectionTerms::new(2.0, 0.0, 0.0)?;
    let (first, row_a): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(41, [1; 3], [0; 3], first_terms, false)?;
    let (second, row_b): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(17, [1; 3], [0; 3], second_terms, false)?;
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let views: [FixtureConditionedView<'_>; 2] = [
        first.project_latest(&row_a, at, limit)?,
        second.project_latest(&row_b, at, limit)?,
    ];
    let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, quorum)?;
    // A's denominator changes from 2 to 7, B stays at 3. Metadata order is immaterial.
    for (parameters, index) in [(plain, 0_usize), (weighted, 1)] {
        let winner: &FixtureConditionedView<'_> = result
            .initial_principal(parameters, &[b, a])?
            .ok_or("initial reference")?;
        assert!(ptr::eq(winner, views.get(index).ok_or("position")?));
    }
    assert_eq!(
        result.initial_principal(plain, &[a]).err(),
        Some(FixturePrincipalError::MetadataCountMismatch)
    );
    assert_eq!(
        result.initial_principal(plain, &[a, a]).err(),
        Some(FixturePrincipalError::DuplicateMetadata { index: 1 })
    );
    assert_eq!(
        result.initial_principal(plain, &[a, other]).err(),
        Some(FixturePrincipalError::UnknownSource { index: 1 })
    );
    let overflow: FixturePrincipalParameters = FixturePrincipalParameters::new(1.0, f64::MAX)?;
    assert!(matches!(
        result.initial_principal(overflow, &[a, b]),
        Err(FixturePrincipalError::Arithmetic {
            step: FixturePrincipalStep::StratumPenalty,
            ..
        })
    ));
    // Tied distances pick the first roster position, despite its higher label.
    // At skew one, 0.5 ns lies strictly between 2^-32 s and 3 * 2^-32 s.
    for (skew, dispersion, expected) in [
        (0.0_f64, 0.0_f64, Some(0_usize)),
        (1.0, 2.0 * Q33_SECOND, Some(1)),
        (f64::MIN_POSITIVE, 0.0, None),
        (1.0, 6.0 * Q33_SECOND, Some(0)),
    ] {
        let left: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0, 0.0, skew)?;
        let right: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0, dispersion, 0.0)?;
        let (older, row): (FixtureConditionedSource, ExactObservationRow) =
            spaced_source(41, [1; 3], [0; 3], left, false, SECOND_NS, true)?;
        let (latest, anchor): (FixtureConditionedSource, ExactObservationRow) =
            agreement_source(17, [1; 3], [0; 3], right, false)?;
        let pair: [FixtureConditionedView<'_>; 2] = [
            older.project_latest(&row, at, limit)?,
            latest.project_latest(&anchor, at, limit)?,
        ];
        assert_eq!(pair[0].fit().elapsed().numerator_magnitude(), 1);
        let comparison: FixtureConditionedAgreement<'_, '_> =
            compare_conditioned(&pair, at, quorum)?;
        assert!(comparison.guaranteed_overlap_q33().is_some());
        let Some(expected): Option<usize> = expected else {
            // The interval encloses this distance, but the scalar product
            // of 0.5 ns with the smallest normal skew is subnormal.
            assert_eq!(
                comparison.initial_principal(plain, &[a, b]).err(),
                Some(FixturePrincipalError::Projection {
                    source: time_core::FixtureProjectionError::Arithmetic {
                        step: time_core::FixtureProjectionStep::Growth,
                        source: time_core::FitError::Arithmetic {
                            stage: time_core::ArithmeticStage::Response,
                            operation: time_core::ArithmeticOperation::Multiply,
                            issue: time_core::ArithmeticIssue::Subnormal,
                        },
                    },
                })
            );
            continue;
        };
        let winner: &FixtureConditionedView<'_> = comparison
            .initial_principal(plain, &[a, b])?
            .ok_or("aged principal")?;
        assert!(ptr::eq(winner, pair.get(expected).ok_or("aged position")?));
    }
    Ok(())
}

/// Exercise the shorter sibling horizon in both representative orders.
/// # Errors
/// Propagate unexpected refusals at projection or the inclusive limit.
/// # Panics
/// Reject reversal, a skipped sibling or a comparison retimed at close.
fn check_operator_close(
    compared: &FixtureConditionedAgreement<'_, '_>,
    at: MonotonicNs,
) -> TestResult {
    assert_eq!(
        compared.check_closing_time(MonotonicNs::new(3 * SECOND_NS - 1)),
        Err(FixtureConditionedError::Chronology)
    );
    compared.check_closing_time(at)?;
    compared.check_closing_time(MonotonicNs::new(3 * SECOND_NS + 17))?;
    assert_eq!(
        compared.check_closing_time(MonotonicNs::new(3 * SECOND_NS + 18)),
        Err(FixtureConditionedError::Projection(
            ConditionedProjectionError::BeyondHorizon
        ))
    );
    assert!(
        compared
            .views()
            .iter()
            .all(|view: &FixtureConditionedView<'_>| view.fit().projected_at() == at)
    );
    Ok(())
}

/// Only the last position grows. A and B at zero must remain in the
/// witness even if the distant third position is a nonvoting sibling.
/// # Errors
/// Preserve input construction, timing and healthy comparison failures.
/// # Panics
/// Fail on a skipped position, changed witness or premature expiry.
fn check_distance_edges(
    terms: FixtureProjectionTerms,
    seconds: f64,
    half_early: bool,
    sibling: bool,
) -> TestResult {
    use FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};
    use time_core::DeclaredOperator;
    let fixed: FixtureProjectionTerms = FixtureProjectionTerms::new(0.5, 0.0, 0.0)?;
    let (a, row_a): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(1, [1; 3], [0; 3], fixed, false)?;
    let (b, row_b): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(2, [1; 3], [0; 3], fixed, false)?;
    let (c, row_c): (FixtureConditionedSource, ExactObservationRow) = spaced_source(
        3,
        [1; 3],
        [10 * DENOMINATOR; 3],
        terms,
        false,
        SECOND_NS,
        half_early,
    )?;
    let first: DeclaredOperator = DeclaredOperator::new(NonZeroU64::MIN);
    let second: DeclaredOperator = DeclaredOperator::new(NonZeroU64::new(2).ok_or("B")?);
    let last: DeclaredOperator = if sibling {
        first
    } else {
        DeclaredOperator::new(NonZeroU64::new(3).ok_or("C")?)
    };
    let bound: FixtureRootDistanceLimit = FixtureRootDistanceLimit::new(seconds)?;
    let q: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let short: ConfiguredQuorum = ConfiguredQuorum::new(4)?;
    let span: MonotonicDurationNs = horizon(2 * SECOND_NS)?;
    let closing: MonotonicNs = MonotonicNs::new(4 * SECOND_NS);
    let excess: Result<(), FixtureConditionedError> = Err(FixtureConditionedError::ExcessDistance);
    // For (0,0,1), one whole second yields 1 exactly. For (1,0,1)
    // the sum's upper endpoint is the adjacent float above 2.
    let upper: f64 = if terms.half_delay_seconds() == 0.0 {
        1.0
    } else {
        2.0_f64.next_up()
    };
    for offset in [0, SECOND_NS - 1, SECOND_NS, SECOND_NS + 1] {
        let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS + offset);
        let views: [FixtureConditionedView<'_>; 3] = [
            a.project_latest(&row_a, at, span)?.for_operator(first),
            b.project_latest(&row_b, at, span)?.for_operator(second),
            c.project_latest(&row_c, at, span)?.for_operator(last),
        ];
        let actual: Result<FixtureConditionedAgreement<'_, '_>, FixtureConditionedError> =
            bound.compare(&views, at, q);
        let outside: bool = half_early || seconds < upper;
        let over_limit: bool = offset > SECOND_NS || (offset == SECOND_NS && outside);
        // The last position still needs a current distance, even as a sibling
        // and even if every submitted position together falls short of q.
        assert_eq!(
            bound.compare(&views, at, short).err(),
            if over_limit {
                excess.err()
            } else {
                Some(FixtureConditionedError::Quorum(
                    QuorumError::InsufficientWorkingGroups,
                ))
            }
        );
        if over_limit {
            assert_eq!(actual.err(), excess.err());
        } else {
            let agreement: FixtureConditionedAgreement<'_, '_> = actual?;
            assert_eq!(
                agreement.check_closing_time(closing),
                if outside { excess } else { Ok(()) }
            );
            assert_eq!(
                agreement.check_closing_time(MonotonicNs::new(4 * SECOND_NS + 1)),
                excess
            );
            assert_eq!(agreement.check_closing_time(at), Ok(()));
        }
        let historical: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, q)?;
        assert_eq!(
            historical.membership().roles(),
            &[
                OuterSupporter,
                OuterSupporter,
                if sibling { Sibling } else { ComparedOnly }
            ]
        );
        historical.check_closing_time(MonotonicNs::new(4 * SECOND_NS + 1))?;
    }
    Ok(())
}

/// Exercise the cap independently of projection horizon and observation expiry.
/// # Errors
/// Preserve rejected input and healthy-boundary failures.
/// # Panics
/// Detect accepting an invalid value or losing a reached arithmetic refusal.
fn check_distance_ceiling() -> TestResult {
    for value in [
        0.0,
        -0.0,
        -1.0,
        f64::MIN_POSITIVE.next_down(),
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
    ] {
        assert_eq!(
            FixtureRootDistanceLimit::new(value).err(),
            Some(FixtureConditionedError::InvalidDistanceLimit)
        );
    }
    let minimum: FixtureRootDistanceLimit = FixtureRootDistanceLimit::new(f64::MIN_POSITIVE)?;
    assert_eq!(format!("{minimum:?}"), "FixtureRootDistanceLimit { .. }");
    let exact: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 1.0)?;
    let rounded: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0, 0.0, 1.0)?;
    for sibling in [false, true] {
        check_distance_edges(exact, 1.0, false, sibling)?;
        check_distance_edges(exact, 1.0_f64.next_down(), false, sibling)?;
        check_distance_edges(exact, 1.0, true, sibling)?;
        check_distance_edges(rounded, 2.0, false, sibling)?;
        check_distance_edges(rounded, 2.0_f64.next_up(), false, sibling)?;
    }
    let maximum: FixtureRootDistanceLimit = FixtureRootDistanceLimit::new(f64::MAX)?;
    let growing: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, f64::MAX)?;
    let (a, first): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(1, [1; 3], [0; 3], growing, false)?;
    let (b, second): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(2, [1; 3], [0; 3], exact, false)?;
    let now: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let end: MonotonicNs = MonotonicNs::new(5 * SECOND_NS);
    for (seconds, cause) in [
        (1, ConditionedProjectionError::BeyondHorizon),
        (
            2,
            ConditionedProjectionError::Arithmetic {
                operation: ConditionedFitOperation::Multiply,
                issue: ConditionedFitIssue::ErrorRange,
            },
        ),
    ] {
        let span: MonotonicDurationNs = horizon(seconds * SECOND_NS)?;
        let views: [FixtureConditionedView<'_>; 2] = [
            a.project_latest(&first, now, span)?,
            b.project_latest(&second, now, span)?,
        ];
        let agreement: FixtureConditionedAgreement<'_, '_> =
            maximum.compare(&views, now, ConfiguredQuorum::new(2)?)?;
        assert_eq!(
            agreement.check_closing_time(end),
            Err(FixtureConditionedError::Projection(cause))
        );
        assert_eq!(agreement.check_closing_time(now), Ok(()));
    }
    Ok(())
}

/// Independently intersect all original groups or all but each possible
/// omitted group. Capture both extremes even if the union has a gap.
fn omission_hull(
    originals: &[(i64, i64)],
    budget: FixtureOperatorFaultBudget,
) -> Option<(i64, i64)> {
    let mut hull: Option<(i64, i64)> = None;
    for omitted in 0..originals.len() {
        let mut left: i64 = i64::MIN;
        let mut right: i64 = i64::MAX;
        for (index, &(low, high)) in originals.iter().enumerate() {
            if budget == FixtureOperatorFaultBudget::OneFault && omitted == index {
                continue;
            }
            left = left.max(low);
            right = right.min(high);
        }
        if left <= right {
            hull = Some(match hull {
                Some((a, b)) => (a.min(left), b.max(right)),
                None => (left, right),
            });
        }
        if budget == FixtureOperatorFaultBudget::NoFaults {
            break;
        }
    }
    hull
}

/// Compare actual projected endpoints with exact center and radius ticks.
/// The first declared position represents a group independently of selection.
/// # Errors
/// Propagate failed observation, projection, grouping or comparison.
/// # Panics
/// Require both original preconditions, every possible component and redaction.
fn support_trial(
    geometry: &[(u8, i64, u8)],
    at: MonotonicNs,
    horizon: MonotonicDurationNs,
) -> TestResult {
    use time_core::DeclaredOperator;
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let ceiling: FixtureRootDistanceLimit = FixtureRootDistanceLimit::new(1.0)?;
    let mut sources: Vec<(FixtureConditionedSource, ExactObservationRow)> = Vec::new();
    for (index, &(_, center, radius)) in geometry.iter().enumerate() {
        let terms: FixtureProjectionTerms =
            FixtureProjectionTerms::new(f64::from(radius) * Q33_SECOND, 0.0, 0.0)?;
        sources.push(agreement_source(
            u64::try_from(index)? + 1,
            [1; 3],
            [i128::from(center) * 1_000_000_000; 3],
            terms,
            false,
        )?);
    }
    let mut views: Vec<FixtureConditionedView<'_>> = Vec::new();
    let mut groups: Vec<u8> = Vec::new();
    let mut originals: Vec<(i64, i64)> = Vec::new();
    for (&(group, center, radius), (source, row)) in geometry.iter().zip(&sources) {
        let low: i64 = center.checked_sub(i64::from(radius)).ok_or("lower")?;
        let high: i64 = center.checked_add(i64::from(radius)).ok_or("upper")?;
        let view: FixtureConditionedView<'_> = source.project_latest(row, at, horizon)?;
        assert_eq!(
            (view.interval().lower(), view.interval().upper()),
            (low, high)
        );
        views.push(view);
        if !groups.contains(&group) {
            groups.push(group);
            originals.push((low, high));
        }
    }
    assert_eq!(
        ceiling
            .compare(&views, at, quorum)?
            .operator_support(FixtureOperatorFaultBudget::NoFaults),
        Err(FixtureConditionedError::Quorum(
            QuorumError::PopulationUnknown
        )),
    );
    let mut declared: Vec<FixtureConditionedView<'_>> = Vec::new();
    for (view, &(group, _, _)) in views.into_iter().zip(geometry) {
        let id: NonZeroU64 = NonZeroU64::new(u64::from(group)).ok_or("group")?;
        declared.push(view.for_operator(DeclaredOperator::new(id)));
    }
    let agreement: FixtureConditionedAgreement<'_, '_> = ceiling.compare(&declared, at, quorum)?;
    let before: Option<(i64, i64)> = agreement.guaranteed_overlap_q33();
    for budget in [
        FixtureOperatorFaultBudget::NoFaults,
        FixtureOperatorFaultBudget::OneFault,
    ] {
        assert_eq!(
            compare_conditioned(&declared, at, quorum)?.operator_support(budget),
            Err(FixtureConditionedError::InvalidDistanceLimit),
        );
        if agreement.guaranteed_overlap_q33().is_none() {
            let parameters: CombineSettings =
                settings(0.0, 1.0, 1.0)?.with_operator_support(budget);
            let strata: Vec<FixturePrincipalStratum> = declared
                .iter()
                .map(|v: &FixtureConditionedView<'_>| {
                    FixturePrincipalStratum::new(v.interval().label(), 2)
                })
                .collect::<Result<Vec<FixturePrincipalStratum>, FixturePrincipalError>>()?;
            assert_eq!(agreement.initial_combination(parameters, &strata)?, None);
        }
        let support: FixtureOperatorSupport = agreement.operator_support(budget)?;
        assert_eq!(support.budget(), budget);
        assert_eq!(usize::from(support.working()), groups.len());
        assert_eq!(support.bounds_q33(), omission_hull(&originals, budget));
        assert_eq!(format!("{support:?}"), "FixtureOperatorSupport { .. }");
        assert_eq!(agreement.guaranteed_overlap_q33(), before);
        agreement.check_closing_time(at)?;
    }
    Ok(())
}

/// Cover the two population limits, disagreement, disconnected components,
/// endpoint contact and a sibling moved ahead of its former representative.
/// # Errors
/// Retain the first failed setup or projection.
fn check_operator_support(at: MonotonicNs, horizon: MonotonicDurationNs) -> TestResult {
    for geometry in [
        &[(1, i64::MIN + 1, 1), (2, i64::MAX - 1, 1)][..],
        &[(1, 0, 10), (2, 0, 10), (3, 0, 10), (4, 2, 1)],
        &[(1, 0, 10), (2, -6, 1), (3, 6, 1)],
        &[(1, 0, 1), (2, 2, 1), (3, 1, 2)],
        &[(1, -6, 1), (2, 0, 1), (3, 6, 1)],
        &[(1, -6, 1), (1, 6, 1), (2, -6, 1), (3, 0, 10)],
        &[(1, 6, 1), (1, -6, 1), (2, -6, 1), (3, 0, 10)],
    ] {
        support_trial(geometry, at, horizon)?;
    }
    let mut maximum: Vec<(u8, i64, u8)> = (1..=14)
        .map(|id: u8| -> (u8, i64, u8) { (id, 0, 10) })
        .collect();
    maximum.extend([(15, -6, 1), (16, 6, 1)]);
    support_trial(&maximum, at, horizon)
}

/// Check grouping on both orders of the same two disagreeing siblings.
/// # Errors
/// Propagate refused observations, projections and quorum construction.
/// # Panics
/// Detect counting endpoints, choosing a better sibling or skipping its checks.
fn check_declared_operators(at: MonotonicNs, limit: MonotonicDurationNs) -> TestResult {
    use FixtureConditionedError::{Batch, Chart, Quorum};
    use time_core::DeclaredOperator;
    let a: DeclaredOperator = DeclaredOperator::new(NonZeroU64::new(40).ok_or("a")?);
    let b: DeclaredOperator = DeclaredOperator::new(NonZeroU64::new(20).ok_or("b")?);
    let c: DeclaredOperator = DeclaredOperator::new(NonZeroU64::new(30).ok_or("c")?);
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(Q33_SECOND, 0.0, 0.0)?;
    let (first, first_row): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(11, [1; 3], [0; 3], terms, false)?;
    let (second, second_row): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(12, [1; 3], [0; 3], terms, false)?;
    let (third, third_row): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(13, [1; 3], [0; 3], terms, false)?;
    let (last, last_row): (FixtureConditionedSource, ExactObservationRow) =
        agreement_source(14, [1; 3], [10_000_000_000; 3], terms, false)?;
    let pair: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let q: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
    for reverse in [false, true] {
        let mut views: [FixtureConditionedView<'_>; 4] = [
            first.project_latest(&first_row, at, limit)?.for_operator(a),
            second
                .project_latest(&second_row, at, limit)?
                .for_operator(b),
            third.project_latest(&third_row, at, limit)?.for_operator(c),
            // Only this sibling has a shorter extrapolation allowance.
            last.project_latest(&last_row, at, horizon(17)?)?
                .for_operator(a),
        ];
        if reverse {
            views.swap(0, 3);
        }
        let compared: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, q)?;
        assert!(ptr::eq(compared.views(), views.as_slice()));
        check_operator_close(&compared, at)?;
        assert_eq!(compared.threshold().working(), 3);
        assert_eq!(compared.selection().population(), 3);
        assert_eq!(
            compared.selection().maximum_depth(),
            if reverse { 2 } else { 3 }
        );
        assert_eq!(compared.guaranteed_overlap_q33().is_some(), !reverse);
        let relaxed: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, pair)?;
        check_group_roles(&compared, &relaxed, reverse);
        let supporters: Vec<u64> = relaxed
            .selection()
            .witnessed()
            .ok_or("missing majority")?
            .supporters()
            .map(NonZeroU64::get)
            .collect();
        assert_eq!(
            supporters,
            if reverse {
                vec![12, 13]
            } else {
                vec![11, 12, 13]
            }
        );
        assert_eq!(
            compare_conditioned(&views, at, ConfiguredQuorum::new(4)?).err(),
            Some(Quorum(QuorumError::InsufficientWorkingGroups))
        );
    }
    let mut mixed: [FixtureConditionedView<'_>; 3] = [
        first.project_latest(&first_row, at, limit)?.for_operator(a),
        second
            .project_latest(&second_row, at, limit)?
            .for_operator(b),
        third.project_latest(&third_row, at, limit)?,
    ];
    let short: ConfiguredQuorum = ConfiguredQuorum::new(4)?;
    for requested in [pair, short] {
        assert_eq!(
            compare_conditioned(&mixed, at, requested).err(),
            Some(Quorum(QuorumError::PopulationUnknown))
        );
    }
    mixed[2] = first.project_latest(&first_row, at, limit)?.for_operator(a);
    for requested in [pair, short] {
        assert_eq!(
            compare_conditioned(&mixed, at, requested).err(),
            Some(Batch(BatchError::DuplicateLabel { later_index: 2 }))
        );
    }
    for generations in [[2, 1, 1], [1, 2, 1], [1, 1, 2]] {
        let (foreign, row): (FixtureConditionedSource, ExactObservationRow) =
            agreement_source(15, generations, [0; 3], terms, false)?;
        let crossed: [FixtureConditionedView<'_>; 3] = [
            first.project_latest(&first_row, at, limit)?.for_operator(a),
            second
                .project_latest(&second_row, at, limit)?
                .for_operator(b),
            foreign.project_latest(&row, at, limit)?.for_operator(a),
        ];
        for requested in [pair, short] {
            assert_eq!(
                compare_conditioned(&crossed, at, requested).err(),
                Some(Chart)
            );
        }
    }
    Ok(())
}

/// Check the original order when the outlier and its sibling swap places.
/// # Panics
/// A different minimum can remove a witness but cannot change representation.
fn check_group_roles(
    strict: &FixtureConditionedAgreement<'_, '_>,
    relaxed: &FixtureConditionedAgreement<'_, '_>,
    reverse: bool,
) {
    use FixturePositionRole::{ComparedOnly, OuterSupporter, Sibling};

    assert_eq!(
        format!("{:?}", strict.membership()),
        "FixtureConditionedMembership { .. }"
    );
    let unanimous: [FixturePositionRole; 4] =
        [OuterSupporter, OuterSupporter, OuterSupporter, Sibling];
    if reverse {
        assert_eq!(
            strict.membership().roles(),
            [ComparedOnly, ComparedOnly, ComparedOnly, Sibling]
        );
        assert_eq!(
            relaxed.membership().roles(),
            [ComparedOnly, OuterSupporter, OuterSupporter, Sibling]
        );
    } else {
        assert_eq!(strict.membership().roles(), unanimous);
        assert_eq!(relaxed.membership().roles(), unanimous);
    }
}

/// Keep the unique maximum and the exact same winning labels while
/// changing true contact to a gap, then test an inconclusive contact.
/// # Errors
/// Propagate construction and projection failures or missing outer witnesses.
/// # Panics
/// Require all winning labels, even when a subset would meet the quorum.
fn check_inner_contact() -> TestResult {
    use FixturePositionRole::{ComparedOnly, OuterSupporter};
    let at: MonotonicNs = MonotonicNs::new(3 * SECOND_NS);
    let limit: MonotonicDurationNs = horizon(SECOND_NS)?;
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
    let unit: FixtureProjectionTerms = FixtureProjectionTerms::new(Q33_SECOND, 0.0, 0.0)?;
    let wide: FixtureProjectionTerms = FixtureProjectionTerms::new(3.0 * Q33_SECOND, 0.0, 0.0)?;
    let (middle, middle_row) = agreement_source(41, [1; 3], [1_000_000_000; 3], wide, false)?;
    let (outlier, outlier_row) = agreement_source(17, [1; 3], [20_000_000_000; 3], unit, false)?;
    for (shift, expected) in [(0, Some((1, 1))), (1, None), (250_000_000, None)] {
        let (left, left_row) = agreement_source(22, [1; 3], [-shift; 3], unit, false)?;
        let (right, right_row) =
            agreement_source(7, [1; 3], [2_000_000_000 + shift; 3], unit, false)?;
        let views: [FixtureConditionedView<'_>; 4] = [
            middle.project_latest(&middle_row, at, limit)?,
            outlier.project_latest(&outlier_row, at, limit)?,
            left.project_latest(&left_row, at, limit)?,
            right.project_latest(&right_row, at, limit)?,
        ];
        let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, quorum)?;
        let witness: &FixtureWitness = result.selection().witnessed().ok_or("outer contact")?;
        assert_eq!(
            (witness.intersection_lower(), witness.intersection_upper()),
            (1, 1)
        );
        assert_eq!(
            witness
                .supporters()
                .map(NonZeroU64::get)
                .collect::<Vec<_>>(),
            [7, 22, 41]
        );
        // Original labels are 41, 17, 22, 7. Even a rounding-only contact
        // keeps all three outer supporters in their original positions.
        assert_eq!(
            result.membership().roles(),
            [OuterSupporter, ComparedOnly, OuterSupporter, OuterSupporter]
        );
        assert_eq!(result.guaranteed_overlap_q33(), expected);
    }

    // The exact sum is one tick. Unlike one exact term, adding two
    // positive halves produces an arithmetic lower bound below one.
    let half: f64 = 0.5 * Q33_SECOND;
    let parts: FixtureProjectionTerms = FixtureProjectionTerms::new(half, half, 0.0)?;
    let (left, left_row) = agreement_source(1, [1; 3], [0; 3], parts, false)?;
    let (right, right_row) = agreement_source(2, [1; 3], [2_000_000_000; 3], unit, false)?;
    let pair: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let views: [FixtureConditionedView<'_>; 2] = [
        left.project_latest(&left_row, at, limit)?,
        right.project_latest(&right_row, at, limit)?,
    ];
    let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, pair)?;
    assert!(result.selection().witnessed().is_some());
    assert_eq!(result.guaranteed_overlap_q33(), None);

    // A zero-width fractional source still wins on the outer grid.
    // Dropping its last label would confirm the first two intervals.
    let point: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    let (last, last_row) = agreement_source(90, [1; 3], [1_000_000_001; 3], point, false)?;
    let triple: [FixtureConditionedView<'_>; 3] = [
        right.project_latest(&right_row, at, limit)?,
        middle.project_latest(&middle_row, at, limit)?,
        last.project_latest(&last_row, at, limit)?,
    ];
    let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&triple, at, pair)?;
    assert_eq!(result.selection().maximum_depth(), 3);
    assert_eq!(result.guaranteed_overlap_q33(), None);
    check_no_principal(&result, &[2, 41, 90])?;
    check_uncertain_center()
}

/// The pairwise rate is two ticks per second. The arithmetic bounds
/// straddle two ticks after one second, so even the true endpoints
/// one and three cannot be guaranteed from the supplied enclosures.
/// # Errors
/// Propagate any unexpected refusal.
/// # Panics
/// Require the interior point of the unrounded interval alone.
fn check_uncertain_center() -> TestResult {
    let phases: [i128; 3] = [-4_000_000_000, 1_000_000_000, 0];
    let radius: FixtureProjectionTerms = FixtureProjectionTerms::new(Q33_SECOND, 0.0, 0.0)?;
    let at: MonotonicNs = MonotonicNs::new(4 * SECOND_NS);
    let limit: MonotonicDurationNs = horizon(SECOND_NS)?;
    let (first, first_row) = agreement_source(1, [1; 3], phases, radius, false)?;
    let (second, second_row) = agreement_source(2, [1; 3], phases, radius, false)?;
    let views: [FixtureConditionedView<'_>; 2] = [
        first.project_latest(&first_row, at, limit)?,
        second.project_latest(&second_row, at, limit)?,
    ];
    let result: FixtureConditionedAgreement<'_, '_> =
        compare_conditioned(&views, at, ConfiguredQuorum::new(2)?)?;
    let witness: &FixtureWitness = result
        .selection()
        .witnessed()
        .ok_or("missing outer interval")?;
    assert_eq!(
        (witness.intersection_lower(), witness.intersection_upper()),
        (0, 4)
    );
    assert_eq!(result.guaranteed_overlap_q33(), Some((2, 2)));
    Ok(())
}

/// Replay one C30 loopback source. The payload fca36dba contains three
/// half-nanosecond midpoints, signed numerators and peer-distance bits.
/// The one-tick radius here is a numerical discriminator only.
/// # Errors
/// Propagate any unexpected rejection of the archived inputs.
/// # Panics
/// Require the projected raw center and original lifetime at comparison.
fn check_loopback_overlap() -> TestResult {
    // Equal weights at precision 1/16. With midpoint x in ns and phase y
    // in Q33 ticks, the pairwise slope sum(dx*dy)/sum(dx^2) is
    // -524729973559263232/61094698724609375 ticks/ns. At age 74736.5 ns
    // the newest raw center is K + 54763595586802951/61094698724609375.
    const K: i64 = -52_726_296_137_871_705;
    let points: Vec<ExactObservationRow> = rows(
        &[(265_960, false), (426_361, true), (534_427, true)],
        &[
            -52_726_296_134_923_998_438_883_328,
            -52_726_296_136_301_682_213_519_360,
            -52_726_296_137_229_807_466_315_776,
        ],
        &[
            4_603_242_033_187_876_975_u64,
            4_603_241_891_970_755_260,
            4_603_241_888_660_609_534,
        ]
        .map(f64::from_bits),
    )?;
    let at: MonotonicNs = MonotonicNs::new(609_164);
    let later: MonotonicNs = MonotonicNs::new(609_165);
    let limit: MonotonicDurationNs = horizon(74_738)?;
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context(), 3)?;
    let unit: FixtureProjectionTerms = FixtureProjectionTerms::new(Q33_SECOND, 0.0, 0.0)?;
    let times: [(u64, u64); 3] = [(324_679, 344_400), (453_706, 464_085), (561_019, 609_164)];
    for (row, (received, admitted)) in points.iter().zip(times) {
        source.append(
            *row,
            1.0 / 16.0,
            MonotonicNs::new(received),
            MonotonicNs::new(received + 284_485),
            MonotonicNs::new(admitted),
            unit,
        )?;
    }
    let view: FixtureConditionedView<'_> = source.project_latest(&points[2], at, limit)?;
    assert_eq!(
        (view.interval().lower(), view.interval().upper()),
        (K - 1, K + 2)
    );
    assert_eq!(
        view.contributors()
            .iter()
            .map(|r| (
                r.key().get(),
                r.received_at().nanoseconds(),
                r.valid_through().nanoseconds()
            ))
            .collect::<Vec<_>>(),
        [
            (1, 324_679, 609_164),
            (2, 453_706, 738_191),
            (3, 561_019, 845_504)
        ]
    );
    assert_eq!(
        source.project_latest(&points[2], later, limit).err(),
        Some(FixtureConditionedError::Expired)
    );
    assert!(source.history().project(context(), later, limit).is_ok());
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(2)?;
    let broad: FixtureProjectionTerms = FixtureProjectionTerms::new(4.0 * Q33_SECOND, 0.0, 0.0)?;
    let (other, row) = spaced_source(
        3,
        [1; 3],
        [i128::from(K) * 1_000_000_000; 3],
        broad,
        false,
        200_000,
        false,
    )?;
    // Two synthetic sources have their own constant histories. All three
    // win even at the two artificial contacts. Two votes would suffice,
    // but ignoring the third supporter would incorrectly confirm them.
    for (delta, expected) in [
        (-2, None),
        (-1, Some((K, K))),
        (2, Some((K + 1, K + 1))),
        (3, None),
    ] {
        let phase: i128 = i128::from(K + delta) * 1_000_000_000;
        let (edge, anchor): (FixtureConditionedSource, ExactObservationRow) =
            spaced_source(2, [1; 3], [phase; 3], unit, false, 200_000, false)?;
        let views: [FixtureConditionedView<'_>; 3] = [
            other.project_latest(&row, at, limit)?,
            edge.project_latest(&anchor, at, limit)?,
            source.project_latest(&points[2], at, limit)?,
        ];
        let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&views, at, quorum)?;
        assert_eq!(result.threshold().required(), 2);
        assert_eq!(result.selection().maximum_depth(), 3);
        assert!(result.selection().witnessed().is_some());
        assert_eq!(result.guaranteed_overlap_q33(), expected);
        assert_eq!(
            compare_conditioned(&views, later, quorum).err(),
            Some(FixtureConditionedError::Chart)
        );
    }
    Ok(())
}
