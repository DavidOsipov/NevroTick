// SPDX-License-Identifier: GPL-2.0-only
//! C66. Check decision-only coordinates, raw anchors and complete fixture populations.
//! Run as a standalone consumer using the S1.2 checkpoint. All clocks, labels and
//! quality terms are declarations. No live acquisition or clock effects.

#![forbid(unsafe_code)]

use std::{
    error::Error,
    io::{self, Write},
    num::NonZeroU64,
    ptr,
};
use time_core::{
    BatchError, ConditionedBatchOutcome, ConditionedHistoryError, ConditionedSelectionError,
    ConditionedWindowError, ConfiguredQuorum, DeclaredObservationContext, ExactObservationRow,
    FixtureConditionedAgreement, FixtureConditionedError, FixtureConditionedSource,
    FixtureConditionedView, FixtureProjectionTerms, compare_conditioned,
    prepare_conditioned_history,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

/// Preserve unexpected constructor, numerical and output errors.
type Check<T> = Result<T, Box<dyn Error>>;
/// Nanoseconds per second.
const SECOND: u64 = 1_000_000_000;

/// Keep all labels except the two under test fixed, without reading a clock.
/// # Errors
/// Reject a zero group or mapping.
fn context(group: u64, mapping: u64) -> Check<DeclaredObservationContext> {
    Ok(DeclaredObservationContext::new(
        NonZeroU64::new(group).ok_or("missing group")?,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::new(mapping).ok_or("missing mapping")?,
        NonZeroU64::MIN,
    ))
}

/// Construct one exact zero-phase observation on the supplied chart.
/// # Errors
/// Retain a missing key or invalid reference diagnosis.
fn row(
    chart: DeclaredObservationContext,
    key: u64,
    whole_ns: u64,
    half: bool,
) -> Check<ExactObservationRow> {
    Ok(ExactObservationRow::new(
        chart,
        NonZeroU64::new(key).ok_or("missing key")?,
        whole_ns,
        half,
        0,
        1.0,
    )?)
}

/// Immediately toward zero from -2^33 seconds the binary64 spacing is 2^-20
/// seconds. Half that step lies strictly between 953 and 954 half-nanoseconds.
/// The last three observations alone determine the common power-of-two scale.
/// # Errors
/// Propagate row, batch and transcript failures.
/// # Panics
/// Require the correct combined index and both original slices on success.
fn earlier(out: &mut impl Write) -> Check<()> {
    let chart: DeclaredObservationContext = context(1, 1)?;
    for (first_half, ticks) in [
        (true, 0_u64),
        (false, 0),
        (false, 1),
        (false, 953),
        (false, 954),
        (false, 955),
        (false, 2_000),
    ] {
        let rows: [ExactObservationRow; 5] = [
            row(chart, 1, 0, first_half)?,
            row(chart, 2, ticks / 2, ticks % 2 == 1)?,
            row(chart, 3, SECOND, false)?,
            row(chart, 4, SECOND << 32, false)?,
            row(chart, 5, SECOND << 33, false)?,
        ];
        let result: Result<ConditionedBatchOutcome<'_>, ConditionedWindowError> =
            prepare_conditioned_history(chart, &rows, 2, 0.25);
        if ticks == 0 {
            assert_eq!(
                result.err(),
                Some(ConditionedWindowError::NonIncreasingReference { index: 1 })
            );
        } else if ticks <= 953 {
            assert_eq!(
                result.err(),
                Some(ConditionedWindowError::RoundedReferenceCollision { index: 1 }),
                "earlier pair at {ticks} half ticks"
            );
        } else {
            let ConditionedBatchOutcome::Prepared(batch) = result? else {
                return Err("missing three-point batch".into());
            };
            assert_eq!(batch.retained_prefix(), 2);
            let current: &[ExactObservationRow] = &rows[2..];
            assert!(ptr::eq(batch.decision_rows(), rows.as_slice()));
            assert!(ptr::eq(batch.original_rows(), current));
            assert_eq!(batch.time_scale_exponent(), 33);
            assert_eq!(batch.phase_scale_exponent(), 0);
            // Exact current coordinates are -1 + 2^-33, -1/2 and +0.
            for (index, bits) in [0xbfef_ffff_fff0_0000, 0xbfe0_0000_0000_0000, 0_u64]
                .into_iter()
                .enumerate()
            {
                assert_eq!(
                    batch
                        .point(index)
                        .ok_or("missing point")?
                        .normalized_reference()
                        .to_bits(),
                    bits
                );
            }
        }
        writeln!(out, "prefix {} {ticks}", u8::from(first_half))?;
    }
    Ok(())
}

/// Hold three timed observations per group until after all comparisons.
/// # Errors
/// Propagate input, history and fixture failures.
fn source(group: u64) -> Check<FixtureConditionedSource> {
    let chart: DeclaredObservationContext = context(group, 1)?;
    let mut held: FixtureConditionedSource = FixtureConditionedSource::new(chart, 3)?;
    let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(1.0 / 1024.0, 0.0, 0.0)?;
    for key in 1..=3 {
        let at: MonotonicNs = MonotonicNs::new(key * SECOND);
        held.append(
            row(chart, key, at.nanoseconds(), false)?,
            1.0,
            at,
            MonotonicNs::new(6 * SECOND),
            at,
            terms,
        )?;
    }
    Ok(held)
}

/// Test a substituted mapping with the same key and payload, then use the
/// original anchors through refusal at 17 and restoration to 16 groups.
/// # Errors
/// Propagate fixture, projection, selection or transcript failures.
/// # Panics
/// Require the inner diagnosis, strict majority, full set and exact Q33 overlap.
fn agreement(out: &mut impl Write) -> Check<()> {
    let chart: DeclaredObservationContext = context(1, 1)?;
    for minimum in [2, 65] {
        assert_eq!(
            FixtureConditionedSource::new(chart, minimum).err(),
            Some(FixtureConditionedError::History(
                ConditionedHistoryError::Selection(ConditionedSelectionError::InvalidMinimum)
            ))
        );
    }
    let full: FixtureConditionedSource = FixtureConditionedSource::new(chart, 64)?;
    assert_eq!(full.history().configured_minimum(), 64);
    let held: Vec<FixtureConditionedSource> = (1..=17).map(source).collect::<Check<_>>()?;
    let at: MonotonicNs = MonotonicNs::new(4 * SECOND);
    let horizon: MonotonicDurationNs = at.duration_since(MonotonicNs::new(0))?;
    let crossed: ExactObservationRow = row(context(1, 2)?, 3, 3 * SECOND, false)?;
    assert_eq!(
        held[0].project_latest(&crossed, at, horizon).err(),
        Some(FixtureConditionedError::Anchor),
        "mapping substitution"
    );
    writeln!(out, "anchor refused")?;
    let mut views: Vec<FixtureConditionedView<'_>> = Vec::with_capacity(17);
    for (group, owner) in (1..=17).zip(&held) {
        let expected: ExactObservationRow = row(context(group, 1)?, 3, 3 * SECOND, false)?;
        views.push(owner.project_latest(&expected, at, horizon)?);
    }
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
    for (range, majority) in [
        (0..15, Some(8)),
        (0..16, Some(9)),
        (0..17, None),
        (1..17, Some(9)),
    ] {
        let first: u64 = u64::try_from(range.start)? + 1;
        let population: &[FixtureConditionedView<'_>] = &views[range];
        let count: usize = population.len();
        let result: Result<FixtureConditionedAgreement<'_, '_>, FixtureConditionedError> =
            compare_conditioned(population, at, quorum);
        if let Some(required) = majority {
            assert!(result.is_ok(), "admit {count} sources");
            let accepted: FixtureConditionedAgreement<'_, '_> = result?;
            assert!(ptr::eq(accepted.views(), population));
            assert_eq!(usize::from(accepted.threshold().working()), count);
            assert_eq!(accepted.threshold().required(), required);
            assert_eq!(accepted.selection().maximum_depth(), count);
            let labels: Vec<u64> = accepted
                .selection()
                .witnessed()
                .ok_or("missing witness")?
                .supporters()
                .map(NonZeroU64::get)
                .collect();
            assert!(labels.into_iter().eq((first..).take(count)));
            // 2^-10 seconds at Q33 is exactly 2^23 ticks on each side of zero.
            assert_eq!(
                accepted.guaranteed_overlap_q33(),
                Some((-8_388_608, 8_388_608))
            );
        } else {
            assert_eq!(
                result.err(),
                Some(FixtureConditionedError::Batch(BatchError::CapacityExceeded))
            );
        }
        writeln!(out, "groups {first} {count}")?;
    }
    Ok(())
}

/// Run the closed table once and report only verified cases.
/// # Errors
/// Retain the first failed check or delivery error.
/// # Panics
/// Fail at the first incorrect API result.
fn main() -> Check<()> {
    let mut out: io::StdoutLock<'_> = io::stdout().lock();
    earlier(&mut out)?;
    agreement(&mut out)?;
    Ok(out.flush()?)
}
