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

use time_core::{
    ConditionedBatchOutcome, ConditionedFit, ConditionedFitError, ConditionedFitIssue,
    ConditionedFitOperation, ConditionedFitStage, ConditionedNormalizedEstimate,
    ConditionedPhaseSeconds, ConditionedPhaseStandardError, ConditionedRateRatio,
    ConditionedRateStandardError, ConditionedResidualRuns, ConditionedResidualScale,
    ConditionedSelection, ConditionedSelectionError, ConditionedSelectionStop,
    ConditionedStandardErrors, ConditionedSuffix, ConditionedSuffixOutcome,
    ConditionedWeightedSecondsSquared, ConditionedWindowError, DeclaredObservationContext,
    ExactObservationRow, PreparedConditionedBatch, PreparedConditionedPoint,
    fit_conditioned_suffix, prepare_conditioned_batch, prepare_conditioned_history,
    prepare_conditioned_suffix,
};
use time_domain::{ExchangeArithmetic, UtcCoordinateQ32, exchange_arithmetic};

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
    let counts = |report: &time_core::ConditionedHistoryReport| -> [usize; 8] {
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
    };
    let decision: Vec<RowSnapshot> = snapshot(history.decision_rows());
    let current: Vec<RowSnapshot> = snapshot(history.original_rows());
    let prior_precision: f64 = history
        .current_precision_seconds()
        .ok_or("missing precision")?;
    let prior: &time_core::ConditionedHistoryReport = history.report().ok_or("missing report")?;
    let prior_counts: [usize; 8] = counts(prior);
    let stop: ConditionedSelectionStop = prior.stop();
    let enclosures: [[u64; 4]; 5] = report_enclosures(prior);

    assert_eq!(history.prepare_append(row, precision).err(), Some(expected));
    assert_eq!(snapshot(history.decision_rows()), decision);
    assert_eq!(snapshot(history.original_rows()), current);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(prior_precision.to_bits())
    );
    let after: &time_core::ConditionedHistoryReport = history.report().ok_or("lost report")?;
    assert_eq!(counts(after), prior_counts);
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

/// Check all five declarations, retained keys, exact midpoint order and warmup.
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
    for i in 0..5 {
        let mut fields: [NonZeroU64; 5] = [one; 5];
        fields[i] = two;
        let [source, config, association, clock, mapping]: [NonZeroU64; 5] = fields;
        let other: DeclaredObservationContext =
            DeclaredObservationContext::new(source, config, association, clock, mapping);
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
