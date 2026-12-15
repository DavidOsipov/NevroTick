// SPDX-License-Identifier: GPL-2.0-only
//! Offline S1.2 replay of the retained CHR-D03 input and a constant control.
//!
//! Build as an external consumer of time-core and time-domain. The C59 task
//! records the input pins, rational targets, compiler invocation and scope.
//! The CSV uses the same signed scalar as the isolated C comparison. This
//! exercises no network, clock or production observation authority.

#![forbid(unsafe_code)]

use std::{
    error::Error,
    io::{self, Write},
    num::NonZeroU64,
};

use time_core::{
    ConditionedBatchOutcome, ConditionedHistoryError, ConditionedHistoryReport,
    ConditionedSelectionStop, ConditionedSuffixOutcome, ConditionedWindowError,
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    FixtureConditionedSource, FixtureConditionedView, FixtureContributor, FixtureProjectionTerms,
    WindowVarianceError, WindowVarianceStage, fit_conditioned_suffix, prepare_conditioned_history,
    prepare_conditioned_suffix,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

/// Fixed comparison input, never read from a live source.
const INPUT: &str =
    include_str!("../../docs/supporting-reviews/chrony-comparison-2026-12-14/history-66.csv");
/// Whole nanoseconds per sample step.
const SECOND: u64 = 1_000_000_000;
/// One phase unit of 2^-20 seconds, expressed over the exact row denominator.
const UNIT: i128 = 8_192_000_000_000;
/// Equal peer distances and a positive precision give unit variance divisors.
const DISTANCE: f64 = 1.0 / 1024.0;
/// Current precision in seconds, independent of the declared peer distance.
const PRECISION: f64 = 1.0 / 1_048_576.0;
/// Any refusal outside the four controlled attempts and the late query fails the replay.
type Check<T> = Result<T, Box<dyn Error>>;

/// Construct an immutable fixture chart with only the mapping label variable.
fn chart(mapping: NonZeroU64) -> DeclaredObservationContext {
    let id: NonZeroU64 = NonZeroU64::MIN;
    DeclaredObservationContext::new(id, id, id, id, mapping, id)
}

/// Read exactly the declared experiment and check the redundant units before replay.
/// # Errors
/// Reject altered coordinates, signs, weights, shape or typed construction.
fn observations() -> Check<Vec<ExactObservationRow>> {
    let mut lines: std::str::Lines<'_> = INPUT.lines();
    if lines.next()
        != Some(concat!(
            "observation,elapsed_seconds,phase_q33_ticks,",
            "phase_corrected_numerator,phase_seconds,relative_weight"
        ))
    {
        return Err("unexpected comparison header".into());
    }
    let mut rows: Vec<ExactObservationRow> = Vec::with_capacity(66);
    for ordinal in 1_u64..=66 {
        let mut fields: std::str::Split<'_, char> = lines.next().ok_or("short trace")?.split(',');
        let key: NonZeroU64 = fields.next().ok_or("key")?.parse()?;
        let second: u64 = fields.next().ok_or("time")?.parse()?;
        let ticks: i128 = fields.next().ok_or("ticks")?.parse()?;
        let numerator: i128 = fields.next().ok_or("numerator")?.parse()?;
        let seconds: &str = fields.next().ok_or("phase")?;
        let positive: bool = ordinal == 1 || ordinal % 5 == 3;
        let phase: &str = if positive {
            "9.5367431640625e-07"
        } else {
            "-9.5367431640625e-07"
        };
        if key.get() != ordinal
            || second != ordinal - 1
            || ticks != if positive { 8192 } else { -8192 }
            || numerator != ticks * i128::from(SECOND)
            || seconds != phase
            || fields.next() != Some("1")
            || fields.next().is_some()
        {
            return Err("comparison row disagrees with the experiment".into());
        }
        rows.push(ExactObservationRow::new(
            chart(NonZeroU64::MIN),
            key,
            second * SECOND,
            false,
            numerator,
            DISTANCE,
        )?);
    }
    if lines.next().is_some() {
        return Err("extra comparison row".into());
    }
    Ok(rows)
}

/// Independently inspect the unpruned first candidate, including warmup divisors.
/// # Errors
/// Reject an unavailable point or missing full suffix.
/// # Panics
/// A prepared divisor differs from the independently declared unit weights.
fn first_runs(rows: &[ExactObservationRow]) -> Check<usize> {
    match prepare_conditioned_history(chart(NonZeroU64::MIN), rows, 0, PRECISION)? {
        ConditionedBatchOutcome::Insufficient(short) => {
            for index in 0..rows.len() {
                assert_eq!(
                    short.variance_divisor(index).map(f64::to_bits),
                    Some(1.0_f64.to_bits())
                );
            }
            Ok(0)
        }
        ConditionedBatchOutcome::Prepared(batch) => {
            for index in 0..rows.len() {
                assert_eq!(
                    batch
                        .point(index)
                        .ok_or("missing point")?
                        .variance_divisor()
                        .to_bits(),
                    1.0_f64.to_bits()
                );
            }
            let ConditionedSuffixOutcome::Ready(first) = prepare_conditioned_suffix(&batch, 0)?
            else {
                return Err("first suffix unavailable".into());
            };
            Ok(fit_conditioned_suffix(&first)?
                .residual_runs()?
                .decision_runs())
        }
    }
}

/// Identify the two independent histories, each with its own receipt ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    /// Original CSV. The first remaining donor expires exactly at the last append.
    Pattern,
    /// Constant +2^-20 s. Every donor stays valid through both final queries.
    Level,
}

impl Trace {
    /// Give key 3 an inclusive cutoff only where it will be pruned.
    fn through(self, key: NonZeroU64) -> MonotonicNs {
        MonotonicNs::new(if self == Self::Pattern && key.get() == 3 {
            65 * SECOND
        } else {
            66 * SECOND
        })
    }
}

/// Check the two independent public slices, including the original bits of every field.
/// # Panics
/// The public slice differs in length, identity, clock, phase or quality.
fn same_rows(actual: &[ExactObservationRow], expected: &[ExactObservationRow]) {
    assert_eq!(actual.len(), expected.len());
    for (saved, row) in actual.iter().zip(expected) {
        assert_eq!(saved.context(), row.context());
        assert_eq!(saved.observation_key(), row.observation_key());
        assert_eq!(saved.reference_whole_ns(), row.reference_whole_ns());
        assert_eq!(saved.reference_half(), row.reference_half());
        assert_eq!(
            saved.corrected_phase_numerator(),
            row.corrected_phase_numerator()
        );
        assert_eq!(
            saved.peer_distance_seconds().to_bits(),
            row.peer_distance_seconds().to_bits()
        );
    }
}

/// Capture the five scalar enclosures for bitwise comparison after each refusal.
fn report_bits(report: &ConditionedHistoryReport) -> [[u64; 4]; 5] {
    let rate: time_core::ConditionedRateRatio = report.frequency_ratio();
    let phase: time_core::ConditionedPhaseSeconds = report.phase_correction_seconds();
    let sse: time_core::ConditionedWeightedSecondsSquared = report.weighted_seconds_squared();
    let rate_error: time_core::ConditionedRateStandardError = report.rate_standard_error();
    let phase_error: time_core::ConditionedPhaseStandardError = report.phase_standard_error();
    [
        [
            rate.value(),
            rate.lower(),
            rate.upper(),
            rate.absolute_error(),
        ],
        [
            phase.value(),
            phase.lower(),
            phase.upper(),
            phase.absolute_error(),
        ],
        [sse.value(), sse.lower(), sse.upper(), sse.absolute_error()],
        [
            rate_error.value(),
            rate_error.lower(),
            rate_error.upper(),
            rate_error.absolute_error(),
        ],
        [
            phase_error.value(),
            phase_error.lower(),
            phase_error.upper(),
            phase_error.absolute_error(),
        ],
    ]
    .map(|values: [f64; 4]| values.map(f64::to_bits))
}

/// Frozen binary64 points from a centered, rationally rounded model.
/// Each pair is (seconds per second, seconds relative to the newest anchor).
/// The 64th and 65th controls distinguish fitting from retaining extra donors.
/// # Panics
/// Either rounded coefficient differs from its precomputed point.
fn check_coefficients(trace: Trace, key: u64, report: &ConditionedHistoryReport) {
    let expected: (u64, u64) = match (trace, key) {
        (Trace::Pattern, 64) => (0xbe22_c12c_12c1_2c13, 0x3e97_6276_2762_7627),
        (Trace::Pattern, 65) => (0xbe03_8138_1381_3814, 0x3e98_cccc_cccc_cccd),
        (Trace::Pattern, 66) => (0xbe35_dea0_436e_6e26, 0x3e94_a529_4a52_94a6),
        (Trace::Pattern, _) => return,
        (Trace::Level, _) => (0, 0),
    };
    assert_eq!(
        (
            report.frequency_ratio().value().to_bits(),
            report.phase_correction_seconds().value().to_bits()
        ),
        expected
    );
}

/// Verify the committed populations and timing at the actual projection owner.
/// # Errors
/// An absent row, projection refusal or missing estimate stops the check.
/// # Panics
/// The retained history, selected suffix, coefficients or receipt evidence disagree.
fn inspect(
    trace: Trace,
    source: &FixtureConditionedSource,
    inputs: &[ExactObservationRow],
) -> Check<()> {
    let anchor: &ExactObservationRow = inputs.last().ok_or("missing newest input")?;
    let history: &time_core::ConditionedHistory = source.history();
    let pruned: bool = trace == Trace::Pattern && anchor.observation_key().get() == 66;
    let (decision, start): (usize, usize) = if pruned { (4, 34) } else { (0, 0) };
    assert_eq!(history.context(), chart(NonZeroU64::MIN));
    assert_eq!(history.configured_minimum(), 6);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(PRECISION.to_bits())
    );
    same_rows(history.decision_rows(), &inputs[decision..]);
    same_rows(history.original_rows(), &inputs[start..]);
    assert_eq!(history.retained_prefix(), start - decision);
    assert_eq!(history.sample_count(), inputs.len() - start);
    if inputs.len() < 3 {
        assert!(history.report().is_none());
        return Ok(());
    }
    let report: &ConditionedHistoryReport = history.report().ok_or("no fitted report")?;
    check_coefficients(trace, anchor.observation_key().get(), report);
    assert_eq!(report.start(), start);
    assert_eq!(report.decision_start(), decision);
    assert_eq!(report.minimum(), inputs.len().min(6));
    assert_eq!(report.stop(), ConditionedSelectionStop::RunsPassed);
    assert_eq!(report.decision_count(), inputs.len() - decision);
    assert_eq!(report.degrees_of_freedom(), inputs.len() - start - 2);
    if pruned {
        assert_eq!(
            (
                report.decision_runs(),
                report.fitted_runs(),
                report.critical_runs()
            ),
            (25, 13, 24)
        );
    }
    let at: MonotonicNs = MonotonicNs::new(anchor.reference_whole_ns());
    let horizon: MonotonicDurationNs =
        MonotonicNs::new(SECOND).duration_since(MonotonicNs::new(0))?;
    let view: FixtureConditionedView<'_> = source.project_latest(anchor, at, horizon)?;
    assert_eq!(view.admitted_at(), at);
    assert_eq!(
        view.terms(),
        FixtureProjectionTerms::new(DISTANCE, 0.0, 0.0)?
    );
    let contributors: &[FixtureContributor] = view.contributors();
    assert_eq!(contributors.len(), inputs.len());
    for (stamp, row) in contributors.iter().zip(inputs) {
        assert_eq!(stamp.key(), row.observation_key());
        assert_eq!(stamp.received_at().nanoseconds(), row.reference_whole_ns());
        assert_eq!(stamp.valid_through(), trace.through(row.observation_key()));
    }
    if anchor.observation_key().get() == 66 {
        let after: MonotonicNs = MonotonicNs::new(65 * SECOND + 1);
        let later: Result<FixtureConditionedView<'_>, FixtureConditionedError> =
            source.project_latest(anchor, after, horizon);
        if pruned {
            assert_eq!(later.err(), Some(FixtureConditionedError::Expired));
        } else {
            assert_eq!(later?.admitted_at(), at);
        }
    }
    Ok(())
}

/// Attempt four invalid replacements before the genuine last observation.
/// # Errors
/// Surface any setup failure or failure to recover the original 65th result.
/// # Panics
/// A refusal changes the previous state or fails to preserve the intended cause.
fn refuse_at_capacity(
    source: &mut FixtureConditionedSource,
    prior: &[ExactObservationRow],
    row: ExactObservationRow,
) -> Check<()> {
    let before: [[u64; 4]; 5] = report_bits(source.history().report().ok_or("no previous fit")?);
    let ctx: DeclaredObservationContext = row.context();
    let key: NonZeroU64 = row.observation_key();
    let tick: u64 = row.reference_whole_ns();
    let phase: i128 = row.corrected_phase_numerator();
    let at: MonotonicNs = MonotonicNs::new(tick);
    let other: NonZeroU64 = NonZeroU64::new(2).ok_or("alternate label")?;
    let duplicate: ExactObservationRow =
        ExactObservationRow::new(ctx, other, tick, false, phase, DISTANCE)?;
    let foreign: ExactObservationRow =
        ExactObservationRow::new(chart(other), key, tick, false, phase, DISTANCE)?;
    let huge: ExactObservationRow =
        ExactObservationRow::new(ctx, key, tick, false, phase, f64::MAX)?;
    let quality: ConditionedWindowError = ConditionedWindowError::Quality {
        cause: WindowVarianceError::Arithmetic {
            stage: WindowVarianceStage::Ratio,
        },
    };
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(0.0, 0.0, 0.0)?;
    for (candidate, end, cause) in [
        (
            duplicate,
            at,
            FixtureConditionedError::History(ConditionedHistoryError::DuplicateObservationKey),
        ),
        (
            foreign,
            at,
            FixtureConditionedError::History(ConditionedHistoryError::ContextMismatch),
        ),
        (
            huge,
            at,
            FixtureConditionedError::History(ConditionedHistoryError::Window(quality)),
        ),
        (
            row,
            MonotonicNs::new(65 * SECOND - 1),
            FixtureConditionedError::Expired,
        ),
    ] {
        assert_eq!(
            source.append(candidate, PRECISION / 2.0, at, end, at, terms),
            Err(cause)
        );
        inspect(Trace::Pattern, source, prior)?;
        let report: &ConditionedHistoryReport = source.history().report().ok_or("lost fit")?;
        assert_eq!(report_bits(report), before);
        assert_eq!(
            (
                report.decision_runs(),
                report.fitted_runs(),
                report.critical_runs()
            ),
            (27, 27, 26)
        );
    }
    Ok(())
}

/// Append in order and emit one record per transition for independent rational readback.
/// # Errors
/// Propagate a lost write, failed calculation or unexpected refusal.
/// # Panics
/// A run count, rollback, publication or timing observation violates the scenario.
fn replay(trace: Trace, rows: &[ExactObservationRow], out: &mut impl Write) -> Check<()> {
    let mut source: FixtureConditionedSource =
        FixtureConditionedSource::new(chart(NonZeroU64::MIN), 6)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(DISTANCE, 0.0, 0.0)?;
    for (index, &row) in rows.iter().enumerate() {
        let count: usize = index + 1;
        let input: &[ExactObservationRow] = &rows[count.saturating_sub(64)..count];
        let first: usize = first_runs(input)?;
        if trace == Trace::Pattern && count == 66 {
            assert_eq!(first, 26);
            refuse_at_capacity(&mut source, &rows[1..65], row)?;
        }
        let at: MonotonicNs = MonotonicNs::new(row.reference_whole_ns());
        source.append(
            row,
            PRECISION,
            at,
            trace.through(row.observation_key()),
            at,
            terms,
        )?;
        inspect(trace, &source, input)?;
        write!(out, "{trace:?} {count} {}", input.len())?;
        if let Some(report) = source.history().report() {
            write!(
                out,
                " {first} {} {} {} {} {} {} {} {}",
                report.start(),
                report.decision_start(),
                report.minimum(),
                report.decision_count(),
                report.decision_runs(),
                report.fitted_runs(),
                report.critical_runs(),
                row.corrected_phase_numerator()
            )?;
            for bits in report_bits(report).iter().take(2).flatten() {
                write!(out, " {bits:016x}")?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

/// Run both complete histories with no shared state or live authorities.
/// # Errors
/// Fail the process if the pinned input, replay or output fails.
/// # Panics
/// A committed history or a controlled refusal violates its declared contract.
fn main() -> Check<()> {
    let mut rows: Vec<ExactObservationRow> = observations()?;
    let mut output: io::StdoutLock<'_> = io::stdout().lock();
    replay(Trace::Pattern, &rows, &mut output)?;
    for row in &mut rows {
        *row = ExactObservationRow::new(
            row.context(),
            row.observation_key(),
            row.reference_whole_ns(),
            false,
            UNIT,
            DISTANCE,
        )?;
    }
    replay(Trace::Level, &rows, &mut output)?;
    output.flush()?;
    Ok(())
}
