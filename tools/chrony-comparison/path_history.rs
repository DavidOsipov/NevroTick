// SPDX-License-Identifier: GPL-2.0-only
//! CHR-D07. Standalone Core consumer for the checked Engine traces.
//!
//! The private replay supplies 23 path records and a separate 13-record delay trace.
//! These are synthetic group, path and association declarations. No production
//! graph, clock authority, operator independence or live route detection.

#![forbid(unsafe_code)]

use std::{error::Error, io::Read, num::NonZeroU64};
use time_core::{
    ConditionedHistory, ConditionedHistoryError, ConditionedHistoryReport, ConfiguredQuorum,
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedAgreement,
    FixtureConditionedError, FixtureConditionedSource, FixtureConditionedView,
    FixtureProjectionTerms, FixtureWitness, PreparedFixtureConditionedAppend, compare_conditioned,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

/// Exact wire-free experiment extent. Check against the independent model before compilation.
const TRACE: &[u8; 23 * 96] = include_bytes!("observations");
/// Independent same-chart trace. Absolute quality refusals never reach Core.
const DELAY: &[u8; 13 * 96] = include_bytes!("delay-observations");
/// The current precision of this fixture, in seconds.
const QUANTUM: f64 = 1.0 / 1024.0;
/// Measurement and numerical refusals propagate to the process.
type Check<T> = Result<T, Box<dyn Error>>;

/// External experiment declaration. None of these changes is inferred from delay.
#[derive(Clone, Copy)]
enum Scenario {
    /// C61 changes the association before the sixth slot.
    Association,
    /// C68 advances the path generation on one association.
    Path,
    /// C71 leaves all six labels unchanged, even across a gap.
    Unchanged,
}

/// Retain a complete observation and the terms of the declared eligibility window.
#[derive(Clone, Copy)]
struct Observation {
    /// Exact original midpoint, phase numerator and peer distance.
    row: ExactObservationRow,
    /// Trailing local receive, before processing.
    received: MonotonicNs,
    /// Processing instant projected from the same run origin.
    processed: MonotonicNs,
    /// Inclusive last permitted use, fixed at receipt.
    through: MonotonicNs,
    /// Root terms for raw projection, distinct from the peer weight.
    terms: FixtureProjectionTerms,
}

/// Take the next fixed field without dropping trailing data.
/// # Errors
/// Reject truncation at the first incomplete field.
fn take<const N: usize>(input: &mut &[u8]) -> std::io::Result<[u8; N]> {
    let mut bytes: [u8; N] = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

impl Observation {
    /// Bind the measured coordinates to a declared association and lifetime.
    /// # Errors
    /// Reject invalid labels, times, terms or exact observation construction.
    /// # Panics
    /// A changed field order, age or root/peer relationship fails the replay.
    fn read(record: &[u8; 96], scenario: Scenario) -> Check<Self> {
        let mut input: &[u8] = record;
        let group: NonZeroU64 =
            NonZeroU64::new(u64::from_le_bytes(take(&mut input)?)).ok_or("group")?;
        let key: NonZeroU64 =
            NonZeroU64::new(u64::from_le_bytes(take(&mut input)?)).ok_or("key")?;
        let midpoint: u64 = u64::from_le_bytes(take(&mut input)?);
        let phase: i128 = i128::from_le_bytes(take(&mut input)?);
        let receive: u64 = u64::from_le_bytes(take(&mut input)?);
        let admission: u64 = u64::from_le_bytes(take(&mut input)?);
        let age: u64 = u64::from_le_bytes(take(&mut input)?);
        let peer: f64 = f64::from_le_bytes(take(&mut input)?);
        let delay: f64 = f64::from_le_bytes(take(&mut input)?);
        let dispersion: f64 = f64::from_le_bytes(take(&mut input)?);
        let root: f64 = f64::from_le_bytes(take(&mut input)?);
        assert_eq!(input, []);
        assert_eq!(admission.checked_sub(receive), Some(age));
        assert_eq!(peer.to_bits(), (delay / 2.0 + dispersion).to_bits());
        assert_eq!(root.to_bits(), (peer + 1.0 / 512.0).to_bits());
        let one: NonZeroU64 = NonZeroU64::MIN;
        let (association, path, life): (NonZeroU64, NonZeroU64, u64) = match scenario {
            Scenario::Path => (one, group.checked_add(1).ok_or("path")?, 3_013_000_000),
            Scenario::Unchanged => (one, one, 8_375_000_000),
            Scenario::Association if key.get() < 6 => (one, one, 9_000_000_000),
            Scenario::Association => (NonZeroU64::new(2).ok_or("association")?, one, 2_013_000_000),
        };
        let context: DeclaredObservationContext =
            DeclaredObservationContext::new(group, one, association, one, one, path);
        Ok(Self {
            row: ExactObservationRow::new(context, key, midpoint, false, phase, peer)?,
            received: MonotonicNs::new(receive),
            processed: MonotonicNs::new(admission),
            through: MonotonicNs::new(receive.checked_add(life).ok_or("expiry")?),
            // Advertised root delay is exactly zero on all three traces.
            terms: FixtureProjectionTerms::new(delay / 2.0, dispersion + 1.0 / 512.0, 1.0 / 64.0)?,
        })
    }

    /// Apply exactly the supplied observation to this owner.
    /// # Errors
    /// Return the original append refusal without retrying or renewing any time.
    fn apply(&self, source: &mut FixtureConditionedSource) -> Result<(), FixtureConditionedError> {
        source.append(
            self.row,
            QUANTUM,
            self.received,
            self.through,
            self.processed,
            self.terms,
        )
    }

    /// Stage the same observation at the original processing instant.
    /// # Errors
    /// Propagate a refused receipt or numerical preparation before publication.
    fn stage<'a>(
        &self,
        source: &'a mut FixtureConditionedSource,
    ) -> Result<PreparedFixtureConditionedAppend<'a>, FixtureConditionedError> {
        source.prepare_append(
            self.row,
            QUANTUM,
            self.received,
            self.through,
            self.processed,
            self.terms,
        )
    }
}

/// Check the retained rows and the complete bounded population after a decision.
/// # Panics
/// Fail on any crossed context, timestamp, key, phase, quality or precision.
fn retained(source: &FixtureConditionedSource, expected: &[Observation]) {
    let history: &ConditionedHistory = source.history();
    assert_eq!(history.configured_minimum(), 3);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(QUANTUM.to_bits())
    );
    assert_eq!(history.sample_count(), expected.len());
    assert_eq!(history.retained_prefix(), 0);
    assert_eq!(history.report().is_some(), expected.len() >= 3);
    assert_eq!(history.decision_rows().len(), expected.len());
    if let Some(report) = history.report() {
        assert_eq!(report.minimum(), 3);
        assert_eq!(report.decision_count(), expected.len());
        assert_eq!(report.frequency_ratio().value().to_bits(), 0);
        assert_eq!(report.weighted_seconds_squared().value().to_bits(), 0);
    }
    for (actual, original) in history.decision_rows().iter().zip(expected) {
        assert_eq!(actual.context(), original.row.context());
        assert_eq!(actual.observation_key(), original.row.observation_key());
        assert_eq!(
            actual.reference_whole_ns(),
            original.row.reference_whole_ns()
        );
        assert!(!actual.reference_half());
        assert_eq!(
            actual.corrected_phase_numerator(),
            original.row.corrected_phase_numerator()
        );
        assert_eq!(
            actual.peer_distance_seconds().to_bits(),
            original.row.peer_distance_seconds().to_bits()
        );
    }
}

/// Publish the fourth accepted receipt after processing, using the first
/// receipt's original inclusive lifetime. Exercise expiry on a separate owner.
/// # Errors
/// Propagate unexpected preparation, finalization or projection failures.
/// # Panics
/// Require original timings before and after a delayed decision, including
/// the old fit if the final guard refuses the update.
fn delayed_publication(rows: &[Observation]) -> Check<()> {
    let last: &Observation = &rows[3];
    assert_eq!(last.processed.nanoseconds(), 4_522_625_000);
    let cutoff: MonotonicNs = MonotonicNs::new(9_515_625_000);
    let limit: MonotonicDurationNs = cutoff.duration_since(MonotonicNs::new(0))?;
    for delay in [0_u64, 1] {
        let mut source: FixtureConditionedSource = build(&rows[..3])?;
        let pending: PreparedFixtureConditionedAppend<'_> = last.stage(&mut source)?;
        assert_eq!(pending.input_rows().len(), 4);
        assert_eq!(pending.contributors().len(), 4);
        for ((row, stamp), original) in pending
            .input_rows()
            .iter()
            .zip(pending.contributors())
            .zip(rows)
        {
            assert_eq!(row.context(), original.row.context());
            assert_eq!(row.observation_key(), original.row.observation_key());
            assert_eq!(stamp.key(), row.observation_key());
            assert_eq!(stamp.received_at(), original.received);
            assert_eq!(stamp.valid_through(), original.through);
        }
        let result: Result<(), FixtureConditionedError> =
            pending.commit_at(MonotonicNs::new(9_515_625_000 + delay), QUANTUM);
        let (count, admission): (usize, MonotonicNs) = if delay == 0 {
            result?;
            (4, cutoff)
        } else {
            assert_eq!(result, Err(FixtureConditionedError::Expired));
            (3, MonotonicNs::new(2_528_625_000))
        };
        retained(&source, &rows[..count]);
        let published: FixtureConditionedView<'_> =
            source.project_latest(&rows[count - 1].row, cutoff, limit)?;
        assert_eq!(published.admitted_at(), admission);
        assert_eq!(published.contributors().len(), count);
        for (stamp, original) in published.contributors().iter().zip(rows) {
            assert_eq!(stamp.key(), original.row.observation_key());
            assert_eq!(stamp.received_at(), original.received);
            assert_eq!(stamp.valid_through(), original.through);
        }
    }
    Ok(())
}

/// Warm a distinct history, checking that the two initial rows remain unreported.
/// # Errors
/// Preserve the first refused row or invalid history.
/// # Panics
/// Fail on a lost prefix or a premature fitted report.
fn build(rows: &[Observation]) -> Check<FixtureConditionedSource> {
    let first: &Observation = rows.first().ok_or("empty history")?;
    let mut source: FixtureConditionedSource =
        FixtureConditionedSource::new(first.row.context(), 3)?;
    for (index, row) in rows.iter().enumerate() {
        row.apply(&mut source)?;
        retained(&source, &rows[..=index]);
    }
    Ok(source)
}

/// Check the retained evidence at the actual comparison, including the anchor's processing time.
/// # Errors
/// Return a projection failure or missing comparison operand.
/// # Panics
/// Fail on incorrect contributors, biased center, fit, age, interval or cutoff behavior.
fn view<'a>(
    source: &'a FixtureConditionedSource,
    rows: &[Observation],
    at: MonotonicNs,
) -> Check<FixtureConditionedView<'a>> {
    let last: &Observation = rows.last().ok_or("no anchor")?;
    let horizon: MonotonicDurationNs = at.duration_since(MonotonicNs::new(0))?;
    let result: FixtureConditionedView<'a> = source.project_latest(&last.row, at, horizon)?;
    assert_eq!(result.admitted_at(), last.processed);
    assert_eq!(result.contributors().len(), 3);
    for (stamp, row) in result.contributors().iter().zip(rows) {
        assert_eq!(stamp.key(), row.row.observation_key());
        assert_eq!(stamp.received_at(), row.received);
        assert_eq!(stamp.valid_through(), row.through);
    }
    let report: &ConditionedHistoryReport = result.fit().report();
    assert_eq!(report.weighted_seconds_squared().value().to_bits(), 0);
    assert_eq!(report.frequency_ratio().value().to_bits(), 0);
    assert_eq!(result.fit().phase_correction_seconds().value().to_bits(), 0);
    let (phase, low, high): (i128, i64, i64) = match at.nanoseconds() {
        7_403_625_000 => (536_870_912_000_000_000, -1_204_461_503, 2_278_203_327),
        8_653_625_000 => (-536_870_912_000_000_000, -3_402_276_799, 2_328_534_975),
        _ => return Err("unexpected evaluation instant".into()),
    };
    assert_eq!(result.fit().newest_row().corrected_phase_numerator(), phase);
    assert_eq!(result.interval().lower(), low);
    assert_eq!(result.interval().upper(), high);
    let expired: MonotonicNs = MonotonicNs::new(at.nanoseconds().checked_add(1).ok_or("expiry")?);
    assert!(matches!(
        source.project_latest(&last.row, expired, horizon),
        Err(FixtureConditionedError::Expired)
    ));
    Ok(result)
}

/// Check recovery after the refused spike, the announced replacement and a slow last row.
/// # Errors
/// Preserve any unexpected read, append or selection refusal.
/// # Panics
/// Reject mixed history, renewal on delay, altered populations or different common bounds.
fn main() -> Check<()> {
    let (records, remainder): (&[[u8; 96]], &[u8]) = TRACE.as_chunks();
    assert_eq!(remainder, []);
    let rows: Vec<Observation> = records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            Observation::read(
                record,
                if index >= 14 {
                    Scenario::Path
                } else {
                    Scenario::Association
                },
            )
        })
        .collect::<Check<Vec<Observation>>>()?;
    unchanged_path()?;
    delayed_publication(&rows[..4])?;
    let mut old: FixtureConditionedSource = build(&rows[..4])?;
    assert_eq!(
        old.history()
            .original_rows()
            .iter()
            .map(|r: &ExactObservationRow| r.observation_key().get())
            .collect::<Vec<u64>>(),
        [1, 2, 3, 5]
    );
    assert_eq!(
        rows[4].apply(&mut old),
        Err(FixtureConditionedError::History(
            ConditionedHistoryError::ContextMismatch
        ))
    );
    retained(&old, &rows[..4]);
    let mut slow: FixtureConditionedSource = build(&rows[4..6])?;
    assert_eq!(
        rows[13].apply(&mut slow),
        Err(FixtureConditionedError::Expired)
    );
    retained(&slow, &rows[4..6]);
    assert_eq!(
        rows[6]
            .stage(&mut slow)?
            .commit_at(MonotonicNs::new(7_403_625_001), QUANTUM),
        Err(FixtureConditionedError::Expired)
    );
    retained(&slow, &rows[4..6]);
    let mut first: FixtureConditionedSource = build(&rows[4..6])?;
    rows[6]
        .stage(&mut first)?
        .commit_at(MonotonicNs::new(7_403_625_000), QUANTUM)?;
    retained(&first, &rows[4..7]);
    let second: FixtureConditionedSource = build(&rows[7..10])?;
    let third: FixtureConditionedSource = build(&rows[10..13])?;
    let at: MonotonicNs = MonotonicNs::new(7_403_625_000);
    let views: [FixtureConditionedView<'_>; 3] = [
        view(&first, &rows[4..7], at)?,
        view(&second, &rows[7..10], at)?,
        view(&third, &rows[10..13], at)?,
    ];
    let common: FixtureConditionedAgreement<'_, '_> =
        compare_conditioned(&views, at, ConfiguredQuorum::new(3)?)?;
    assert_eq!(common.threshold().required(), 3);
    assert_eq!(common.selection().population(), 3);
    let witness: &FixtureWitness = common.selection().witnessed().ok_or("no witness")?;
    assert_eq!(
        witness
            .supporters()
            .map(NonZeroU64::get)
            .collect::<Vec<u64>>(),
        [1, 2, 3]
    );
    assert_eq!(
        common.guaranteed_overlap_q33(),
        Some((-1_204_461_502, 2_278_203_326))
    );
    longer_return(&mut old, &rows)?;
    println!(
        "{} {} {} {}",
        common.selection().population(),
        witness.witness(),
        views[0].interval().upper(),
        at.nanoseconds()
    );
    Ok(())
}

/// Challenge a warm source twice with an absolutely admissible 40/64 s RTT.
/// No external path or association change is declared during the gap.
/// # Errors
/// Return the first transfer, warmup, retirement or projection failure.
/// # Panics
/// Require the unchanged old population on denial and only fresh rows on recovery.
fn unchanged_path() -> Check<()> {
    use FixtureConditionedError::{Chronology, ExcessDelay, Expired, RestartUnavailable};
    let (records, remainder): (&[[u8; 96]], &[u8]) = DELAY.as_chunks();
    assert_eq!(remainder, []);
    let rows: Vec<Observation> = records
        .iter()
        .map(|record: &[u8; 96]| Observation::read(record, Scenario::Unchanged))
        .collect::<Check<Vec<Observation>>>()?;
    let chart: DeclaredObservationContext = rows[0].row.context();
    let mut source: FixtureConditionedSource =
        FixtureConditionedSource::with_delay_ratio(chart, 3, 9.0 / 8.0)?;
    for row in &rows[..6] {
        row.apply(&mut source)?;
    }
    assert_eq!(rows[6].stage(&mut source).err(), Some(ExcessDelay));
    retained(&source, &rows[..6]);
    rows[7].apply(&mut source)?;
    assert_eq!(rows[8].apply(&mut source), Err(ExcessDelay));
    let accepted: Vec<Observation> = [&rows[..6], &rows[7..8]].concat();
    retained(&source, &accepted);
    let first_cutoff: MonotonicNs = MonotonicNs::new(8_890_625_000);
    let horizon: MonotonicDurationNs = first_cutoff.duration_since(MonotonicNs::new(0))?;
    let prior: FixtureConditionedView<'_> =
        source.project_latest(&rows[7].row, first_cutoff, horizon)?;
    assert_eq!(prior.admitted_at(), rows[7].processed);
    assert_eq!(prior.contributors().len(), 7);
    for (stamp, row) in prior.contributors().iter().zip(&accepted) {
        assert_eq!(stamp.key(), row.row.observation_key());
        assert_eq!(stamp.received_at(), row.received);
        assert_eq!(stamp.valid_through(), row.through);
        assert_eq!(stamp.half_delay_seconds().to_bits(), 0.25_f64.to_bits());
    }
    assert_eq!(rows[9].apply(&mut source), Err(Expired));
    for at in [8_890_625_001, 15_890_625_000] {
        let now: MonotonicNs = MonotonicNs::new(at);
        assert_eq!(
            source.project_latest(&rows[7].row, now, horizon).err(),
            Some(Expired)
        );
        assert_eq!(source.restart_after_expiry(now), Err(RestartUnavailable));
        retained(&source, &accepted);
    }
    source.restart_after_expiry(MonotonicNs::new(15_890_625_001))?;
    assert_eq!(source.history().context(), chart);
    assert!(source.history().decision_rows().is_empty());
    assert_eq!(rows[9].apply(&mut source), Err(Chronology));
    let fresh: &[Observation] = &rows[10..];
    assert_eq!(fresh.len(), 3);
    for (index, row) in fresh.iter().enumerate() {
        assert_eq!(row.row.observation_key().get(), [17, 19, 20][index]);
        row.stage(&mut source)?.commit_at(row.processed, QUANTUM)?;
        retained(&source, &fresh[..=index]);
    }
    let last: &Observation = &fresh[2];
    let view: FixtureConditionedView<'_> =
        source.project_latest(&last.row, last.processed, horizon)?;
    assert_eq!(view.admitted_at().nanoseconds(), 19_653_625_000);
    assert_eq!(view.contributors().len(), 3);
    for (stamp, row) in view.contributors().iter().zip(fresh) {
        assert_eq!(stamp.key(), row.row.observation_key());
        assert_eq!(stamp.received_at(), row.received);
        assert_eq!(stamp.valid_through(), row.through);
        assert_eq!(stamp.half_delay_seconds().to_bits(), 0.3125_f64.to_bits());
    }
    // True zero remains inside the interval despite the new apparent lag.
    assert_eq!(
        view.fit().newest_row().corrected_phase_numerator(),
        -536_870_912_000_000_000
    );
    assert_eq!(view.interval().lower(), -3_402_276_799);
    assert_eq!(view.interval().upper(), 2_328_534_975);
    Ok(())
}

/// Reuse the original owner across an announced change on the same association.
/// # Errors
/// Propagate unexpected context, expiry, history or agreement refusals.
/// # Panics
/// Require only the fresh path in the fit and every original cutoff at selection.
fn longer_return(old: &mut FixtureConditionedSource, rows: &[Observation]) -> Check<()> {
    let change: MonotonicNs = MonotonicNs::new(5_000_000_000);
    let next: DeclaredObservationContext = rows[14].row.context();
    assert_eq!(
        next.association_generation(),
        old.history().context().association_generation()
    );
    assert_eq!(next.path_generation().get(), 2);
    assert_eq!(
        rows[14].apply(old),
        Err(FixtureConditionedError::History(
            ConditionedHistoryError::ContextMismatch
        ))
    );
    retained(old, &rows[..4]);
    let horizon: MonotonicDurationNs = change.duration_since(MonotonicNs::new(0))?;
    assert_eq!(
        old.project_latest(&rows[3].row, change, horizon)?
            .contributors()
            .len(),
        4
    );
    old.reacquire_path(next, change)?;
    assert_eq!(
        old.project_latest(&rows[3].row, change, horizon).err(),
        Some(FixtureConditionedError::Anchor)
    );
    for (index, expected) in [6, 8, 9].into_iter().enumerate() {
        let row: &Observation = &rows[14 + index];
        assert_eq!(row.row.observation_key().get(), expected);
        assert_eq!(
            row.row.peer_distance_seconds().to_bits(),
            (1337.0_f64 / 4096.0).to_bits()
        );
        row.apply(old)?;
        retained(old, &rows[14..=14 + index]);
    }
    let second: FixtureConditionedSource = build(&rows[17..20])?;
    let third: FixtureConditionedSource = build(&rows[20..23])?;
    let at: MonotonicNs = MonotonicNs::new(8_653_625_000);
    let views: [FixtureConditionedView<'_>; 3] = [
        view(old, &rows[14..17], at)?,
        view(&second, &rows[17..20], at)?,
        view(&third, &rows[20..23], at)?,
    ];
    let common: FixtureConditionedAgreement<'_, '_> =
        compare_conditioned(&views, at, ConfiguredQuorum::new(3)?)?;
    let witness: &FixtureWitness = common.selection().witnessed().ok_or("no new witness")?;
    assert_eq!(witness.witness(), -3_402_276_799);
    assert_eq!(
        witness
            .supporters()
            .map(NonZeroU64::get)
            .collect::<Vec<u64>>(),
        [1, 2, 3]
    );
    assert_eq!(
        common.guaranteed_overlap_q33(),
        Some((-3_402_276_798, 2_328_534_974))
    );
    println!(
        "{} {} {} {}",
        common.selection().population(),
        witness.witness(),
        views[0].interval().upper(),
        at.nanoseconds()
    );
    Ok(())
}
