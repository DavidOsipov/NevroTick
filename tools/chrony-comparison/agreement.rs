// SPDX-License-Identifier: GPL-2.0-only
//! CHR-D05. Replay the finite closed-interval comparison through Core.
//!
//! Run as a standalone external consumer with the C60 settings recorded in S1.3.
//! The first four histories have the two disjoint majorities from the review.
//! The supplied clock chart and population are synthetic. There is no service,
//! production eligibility decision, timer, holdover controller or clock effect.

#![forbid(unsafe_code)]

use std::{
    error::Error,
    io::{self, Write},
    num::NonZeroU64,
};
use time_core::{
    ConditionedPhaseSeconds, ConfiguredQuorum, DeclaredObservationContext, ExactObservationRow,
    FixtureBatch, FixtureConditionedAgreement, FixtureConditionedError, FixtureConditionedSource,
    FixtureConditionedView, FixtureInterval, FixtureMinimum, FixtureOutcomeKind,
    FixtureProjectionTerms, FixtureSelection, FixtureWitness, QuorumError, compare_conditioned,
    select_fixture,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

/// Errors propagate to the process, including output failures.
type Check<T> = Result<T, Box<dyn Error>>;
/// One Q33 tick of phase in seconds.
const TICK: f64 = 1.0 / 8_589_934_592.0;
/// Nanoseconds per nominal fixture second.
const SECOND: u64 = 1_000_000_000;

/// Verify metadata on the original closed intervals and emit their observed decision.
/// # Errors
/// Propagate failed construction, selection or output.
/// # Panics
/// Reject inconsistent metadata, an unexpected disposition or a partial witness.
fn record(batch: &FixtureBatch, minimum: FixtureMinimum, out: &mut impl Write) -> Check<usize> {
    let result: FixtureSelection = select_fixture(batch, minimum)?;
    let depth: usize = result.maximum_depth();
    assert_eq!(result.population(), batch.len());
    assert_eq!(result.minimum(), 3);
    assert_eq!(result.strict_majority(), 2 * depth > batch.len());
    assert_eq!(result.minimum_met(), depth >= 3);

    write!(out, "{}", batch.len())?;
    for (index, span) in batch.iter().enumerate() {
        assert_eq!(span.label().get(), u64::try_from(batch.len() - index)?);
        write!(out, " {}", 10 * span.lower() + span.upper())?;
    }
    write!(
        out,
        " {depth} {:?} {}",
        result.outcome(),
        result.component_count().unwrap_or(0)
    )?;
    let category: usize = match result.outcome() {
        FixtureOutcomeKind::NoMajority => 0,
        FixtureOutcomeKind::InsufficientAgreement => 1,
        FixtureOutcomeKind::UnsupportedAmbiguousFixture => 2,
        FixtureOutcomeKind::WitnessedFixture => 3,
        FixtureOutcomeKind::Empty | FixtureOutcomeKind::InsufficientPopulation => {
            return Err("missing admitted fixture group".into());
        }
    };
    assert_eq!(result.component_count().is_some(), category == 2);
    assert_eq!(result.witnessed().is_some(), category == 3);
    if let Some(witness) = result.witnessed() {
        let point: i64 = witness.witness();
        assert_eq!(point, witness.component_lower());
        assert_eq!(point, witness.intersection_lower());
        assert_eq!(witness.component_upper(), witness.intersection_upper());
        assert_eq!(witness.supporters().len(), depth);
        write!(out, " {point} {}", witness.component_upper())?;
        for label in witness.supporters() {
            write!(out, " {label}")?;
        }
    }
    writeln!(out)?;
    Ok(category)
}

/// Enumerate sorted multisets over all 21 positive-width intervals in [0, 6].
/// Use decreasing labels so that the supporter order is observable.
/// # Errors
/// Refuse incomplete construction, selection or delivery of the observations.
/// # Panics
/// Assert the frozen per-population counts and the finite index range.
fn grid(out: &mut impl Write) -> Check<()> {
    let choices: Vec<(i64, i64)> = (0_i64..6)
        .flat_map(|low: i64| (low + 1..=6).map(move |high: i64| (low, high)))
        .collect();
    assert_eq!(choices.len(), 21);
    let minimum: FixtureMinimum = FixtureMinimum::new(3)?;
    for (count, expected) in [
        (3_usize, [7, 560, 0, 1204]),
        (4, [582, 0, 1866, 8178]),
        (5, [195, 0, 12627, 40308]),
    ] {
        let mut totals: [usize; 4] = [0; 4];
        let mut indexes: Vec<usize> = vec![0; count];
        let mut input: Vec<FixtureInterval> = Vec::with_capacity(count);
        loop {
            input.clear();
            for (i, &index) in indexes.iter().enumerate() {
                let (low, high): (i64, i64) = choices[index];
                input.push(FixtureInterval::new(u64::try_from(count - i)?, low, high)?);
            }
            let batch: FixtureBatch = FixtureBatch::new(&input)?;
            totals[record(&batch, minimum, out)?] += 1;
            let pivot: Option<usize> = indexes
                .iter()
                .rposition(|&index: &usize| index + 1 < choices.len());
            let Some(last) = pivot else {
                break;
            };
            let next: usize = indexes[last] + 1;
            indexes[last..].fill(next);
        }
        assert_eq!(totals, expected);
    }
    Ok(())
}

/// One held history with its independently supplied expected newest row.
struct Held {
    /// Fixture owning the three observations and their timing.
    source: FixtureConditionedSource,
    /// Exact anchor supplied to the projection guard.
    newest: ExactObservationRow,
}

/// Construct a typed fixture label without touching the history.
/// # Errors
/// Reject zero before admission.
fn label(value: u64) -> Check<NonZeroU64> {
    NonZeroU64::new(value).ok_or_else(|| "zero fixture label".into())
}

impl Held {
    /// Append three one-second-spaced observations using exact half-tick phases.
    /// A reissued source starts a new association and uses later keys.
    /// # Errors
    /// Preserve label, time, row, quality and numerical failures.
    fn new(
        group: u64,
        start: u8,
        phases: [i32; 3],
        radius: f64,
        through: u64,
        mapping: u64,
    ) -> Check<Self> {
        let context: DeclaredObservationContext = DeclaredObservationContext::new(
            label(group)?,
            label(1)?,
            label(1 + u64::from(start))?,
            label(1)?,
            label(mapping)?,
            NonZeroU64::MIN,
        );
        let mut source: FixtureConditionedSource = FixtureConditionedSource::new(context, 3)?;
        let terms: FixtureProjectionTerms = FixtureProjectionTerms::new(radius, 0.0, 0.0)?;
        let mut latest: Option<ExactObservationRow> = None;
        for (offset, phase) in phases.into_iter().enumerate() {
            let second: u64 = u64::from(start) + u64::try_from(offset)?;
            let row: ExactObservationRow = ExactObservationRow::new(
                context,
                label(second + 1)?,
                second * SECOND,
                false,
                i128::from(phase) * 500_000_000,
                TICK,
            )?;
            let at: MonotonicNs = MonotonicNs::new(second * SECOND);
            source.append(row, TICK, at, MonotonicNs::new(through), at, terms)?;
            latest = Some(row);
        }
        Ok(Self {
            source,
            newest: latest.ok_or("no new observation")?,
        })
    }

    /// Build an unchanged closed interval in integral Q33 ticks on chart one.
    /// # Errors
    /// Preserve time, interval or row admission failure.
    fn constant(group: u64, start: u8, low: u8, high: u8, through: u64) -> Check<Self> {
        let phase: i32 = i32::from(low) + i32::from(high);
        let width: f64 = f64::from(high) - f64::from(low);
        Self::new(group, start, [phase; 3], width * TICK / 2.0, through, 1)
    }

    /// Project without changing original age or admitting stale data.
    /// # Errors
    /// Return the actual refusal, including an expired original contributor.
    fn view(
        &self,
        at: MonotonicNs,
        horizon: MonotonicDurationNs,
    ) -> Result<FixtureConditionedView<'_>, FixtureConditionedError> {
        self.source.project_latest(&self.newest, at, horizon)
    }
}

/// Verify that a genuinely new third history recovers agreement.
/// A fourth non-supporting group must still count toward the population.
/// # Errors
/// Propagate any unexpected comparison failure.
/// # Panics
/// A changed count, missing original, altered contributor age or different witness fails.
fn recovered(
    views: &[FixtureConditionedView<'_>],
    at: MonotonicNs,
    quorum: ConfiguredQuorum,
) -> Check<()> {
    let result: FixtureConditionedAgreement<'_, '_> = compare_conditioned(views, at, quorum)?;
    assert_eq!(result.views().len(), views.len());
    assert_eq!(result.threshold().configured(), 3);
    assert_eq!(usize::from(result.threshold().working()), views.len());
    assert_eq!(result.threshold().required(), 3);
    assert_eq!(
        result.selection().outcome(),
        FixtureOutcomeKind::WitnessedFixture
    );
    assert_eq!(result.selection().population(), views.len());
    assert_eq!(result.selection().maximum_depth(), 3);
    let witness: &FixtureWitness = result.selection().witnessed().ok_or("missing recovery")?;
    assert_eq!(witness.witness(), 1);
    assert_eq!(
        witness
            .supporters()
            .map(NonZeroU64::get)
            .collect::<Vec<u64>>(),
        [1, 2, 3]
    );
    assert_eq!(result.guaranteed_overlap_q33(), Some((1, 2)));
    for (view, (group, second, end)) in
        result
            .views()
            .iter()
            .zip([(1, 2, 8), (2, 2, 8), (3, 5, 8), (4, 6, 8)])
    {
        assert_eq!(view.interval().label().get(), group);
        assert_eq!(view.admitted_at().nanoseconds(), second * SECOND);
        assert_eq!(view.contributors().len(), 3);
        for (stamp, expected) in view.contributors().iter().zip(second - 2..=second) {
            assert_eq!(stamp.key().get(), expected + 1);
            assert_eq!(stamp.received_at().nanoseconds(), expected * SECOND);
            assert_eq!(stamp.valid_through().nanoseconds(), end * SECOND);
        }
    }
    Ok(())
}

/// Challenge loss and reissue on four distinct logical labels.
/// # Errors
/// Propagate unexpected numerical or policy refusal.
/// # Panics
/// Assertions detect a missing tie, silent vote loss, a reduced quorum or a stale view.
fn sequence() -> Check<()> {
    let quorum: ConfiguredQuorum = ConfiguredQuorum::new(3)?;
    let horizon: MonotonicDurationNs =
        MonotonicNs::new(6 * SECOND).duration_since(MonotonicNs::new(0))?;
    let first: Held = Held::constant(1, 0, 0, 10, 8 * SECOND)?;
    let second: Held = Held::constant(2, 0, 0, 10, 8 * SECOND)?;
    let left: Held = Held::constant(3, 0, 1, 2, 2 * SECOND)?;
    let right: Held = Held::constant(4, 0, 4, 5, 8 * SECOND)?;
    let at: MonotonicNs = MonotonicNs::new(2 * SECOND);
    let initial: [FixtureConditionedView<'_>; 4] = [
        first.view(at, horizon)?,
        second.view(at, horizon)?,
        left.view(at, horizon)?,
        right.view(at, horizon)?,
    ];
    for (view, bounds) in initial.iter().zip([(0, 10), (0, 10), (1, 2), (4, 5)]) {
        assert_eq!((view.interval().lower(), view.interval().upper()), bounds);
    }
    let split: FixtureConditionedAgreement<'_, '_> = compare_conditioned(&initial, at, quorum)?;
    assert_eq!(split.threshold().working(), 4);
    assert_eq!(split.threshold().required(), 3);
    assert_eq!(
        split.selection().outcome(),
        FixtureOutcomeKind::UnsupportedAmbiguousFixture
    );
    assert_eq!(split.selection().maximum_depth(), 3);
    assert_eq!(split.selection().component_count(), Some(2));
    assert!(split.selection().witnessed().is_none());
    assert_eq!(split.guaranteed_overlap_q33(), None);

    // Label 3 expires. The fixture owner withdraws label 4 independently.
    let lost: MonotonicNs = MonotonicNs::new(2 * SECOND + 1);
    assert_eq!(
        compare_conditioned(&initial, lost, quorum).err(),
        Some(FixtureConditionedError::Chart)
    );
    assert_eq!(
        left.view(lost, horizon).err(),
        Some(FixtureConditionedError::Expired)
    );
    assert_eq!(right.view(lost, horizon)?.interval().label().get(), 4);
    let remaining: [FixtureConditionedView<'_>; 2] =
        [first.view(lost, horizon)?, second.view(lost, horizon)?];
    assert_eq!(
        compare_conditioned(&remaining, lost, quorum).err(),
        Some(FixtureConditionedError::Quorum(
            QuorumError::InsufficientWorkingGroups
        ))
    );
    assert_eq!(quorum.value(), 3);

    let retry: MonotonicNs = MonotonicNs::new(5 * SECOND);
    let foreign: Held = Held::new(3, 3, [3; 3], TICK / 2.0, 8 * SECOND, 2)?;
    let mixed: [FixtureConditionedView<'_>; 3] = [
        first.view(retry, horizon)?,
        second.view(retry, horizon)?,
        foreign.view(retry, horizon)?,
    ];
    assert_eq!(
        compare_conditioned(&mixed, retry, quorum).err(),
        Some(FixtureConditionedError::Chart)
    );
    let fresh: Held = Held::constant(3, 3, 1, 2, 8 * SECOND)?;
    recovered(
        &[
            first.view(retry, horizon)?,
            second.view(retry, horizon)?,
            fresh.view(retry, horizon)?,
        ],
        retry,
        quorum,
    )?;
    assert_eq!(
        left.view(retry, horizon).err(),
        Some(FixtureConditionedError::Expired)
    );
    let later: MonotonicNs = MonotonicNs::new(6 * SECOND);
    let dissent: Held = Held::constant(4, 4, 11, 12, 8 * SECOND)?;
    recovered(
        &[
            first.view(later, horizon)?,
            second.view(later, horizon)?,
            fresh.view(later, horizon)?,
            dissent.view(later, horizon)?,
        ],
        later,
        quorum,
    )?;
    Ok(())
}

/// The pulse [1,0,1] in units of three ticks has mean two ticks and zero rate.
/// Only the raw three-tick anchor agrees with two exact three-tick peers.
/// # Errors
/// Propagate any unexpected fit, projection or comparison failure.
/// # Panics
/// Reject use of the fitted mean in place of the raw anchor or the reverse.
fn separate_estimates() -> Check<()> {
    let at: MonotonicNs = MonotonicNs::new(2 * SECOND);
    let horizon: MonotonicDurationNs = at.duration_since(MonotonicNs::new(0))?;
    let pulse: Held = Held::new(1, 0, [6, 0, 6], 0.0, 3 * SECOND, 1)?;
    let peer: Held = Held::constant(2, 0, 3, 3, 3 * SECOND)?;
    let other: Held = Held::constant(3, 0, 3, 3, 3 * SECOND)?;
    let view: FixtureConditionedView<'_> = pulse.view(at, horizon)?;
    let change: ConditionedPhaseSeconds = view.fit().phase_correction_seconds();
    assert_eq!(
        view.fit().newest_row().corrected_phase_numerator(),
        3_000_000_000
    );
    assert_eq!(view.fit().report().frequency_ratio().value().to_bits(), 0);
    assert_eq!(change.value().to_bits(), (-TICK).to_bits());
    assert!(change.lower() <= -TICK && -TICK <= change.upper());
    assert_eq!((view.interval().lower(), view.interval().upper()), (3, 3));
    let views: [FixtureConditionedView<'_>; 3] =
        [view, peer.view(at, horizon)?, other.view(at, horizon)?];
    let result: FixtureConditionedAgreement<'_, '_> =
        compare_conditioned(&views, at, ConfiguredQuorum::new(3)?)?;
    assert_eq!(result.guaranteed_overlap_q33(), Some((3, 3)));
    Ok(())
}

/// Run the timed controls before emitting the finite grid, with one line per case.
/// # Errors
/// Surface numerical refusals or a failed output stream.
/// # Panics
/// A mismatched state, result or population terminates the experiment.
fn main() -> Check<()> {
    sequence()?;
    separate_estimates()?;
    let mut output: io::BufWriter<io::StdoutLock<'_>> = io::BufWriter::new(io::stdout().lock());
    grid(&mut output)?;
    output.flush()?;
    Ok(())
}
