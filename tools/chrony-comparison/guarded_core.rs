// SPDX-License-Identifier: GPL-2.0-only
//! Direct conditioned-history consumer for the disposable C132 Engine fixture build.
//! This draft has no clock authority of its own. It becomes historical committed
//! state only during the original Engine publication decision.

use std::num::NonZeroU64;
use std::sync::{Arc, MutexGuard, Weak};
use std::time::{Duration, Instant};

use time_core::{
    ConditionedHistory, DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    FixtureConditionedSource, FixtureContributor, FixtureEnclosureError, FixtureProjectionTerms,
    PreparedFixtureConditionedAppend,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

use super::{
    ActivePower, FixtureMapping, FixtureMappingLease, FixtureMappingState, ManagedProtectedHistory,
    ManagedReceivingContext, PreparedSeries, PublicationRefusal, PublishedSeries,
    SeriesMeasurement,
};
use crate::nts_ke_experiment::Failure;

/// One original row in the invocation chart, with its absolute inclusive lifetime.
#[derive(Clone, Copy)]
struct Input {
    /// Checked Core row.
    row: ExactObservationRow,
    /// Original trailing receive.
    received: MonotonicNs,
    /// Last eligible nanosecond in the same chart.
    through: MonotonicNs,
    /// Original root half-delay and dispersion, with the separately declared fixture skew.
    terms: FixtureProjectionTerms,
    /// The uncombined root components have their own original bits.
    root: [u64; 2],
}

impl Input {
    /// Convert original checked values without an exported intermediate record.
    /// # Errors
    /// Reject exhausted coordinates, invalid Core construction or invalid terms.
    fn new(
        original: &SeriesMeasurement,
        chart: DeclaredObservationContext,
        terminal: MonotonicNs,
        remaining: Duration,
    ) -> Result<Self, Failure> {
        let key: NonZeroU64 = u64::try_from(original.serial())
            .ok()
            .and_then(NonZeroU64::new)
            .ok_or(Failure::Control)?;
        let reference: crate::ExperimentalReferenceNs = original.reference();
        let row: ExactObservationRow = ExactObservationRow::new(
            chart,
            key,
            reference.whole_nanoseconds(),
            reference.has_half_nanosecond(),
            original.phase(),
            original.distance(),
        )
        .map_err(|_| Failure::Control)?;
        let through: MonotonicNs = MonotonicNs::new(
            terminal
                .nanoseconds()
                .checked_add(nanos(remaining)?)
                .ok_or(Failure::Deadline)?,
        );
        let [delay, dispersion]: [f64; 2] = original.root_terms();
        let terms: FixtureProjectionTerms =
            FixtureProjectionTerms::new(delay / 2.0, dispersion, 1.0 / 64.0)
                .map_err(|_| Failure::Control)?;
        Ok(Self {
            row,
            received: MonotonicNs::new(original.received_ns()),
            through,
            terms,
            root: [delay.to_bits(), dispersion.to_bits()],
        })
    }

    /// Compare the constructed representation directly to the original Engine values.
    fn matches(&self, original: &SeriesMeasurement) -> bool {
        let reference: crate::ExperimentalReferenceNs = original.reference();
        Some(self.row.observation_key().get()) == u64::try_from(original.serial()).ok()
            && self.row.reference_whole_ns() == reference.whole_nanoseconds()
            && self.row.reference_half() == reference.has_half_nanosecond()
            && self.row.corrected_phase_numerator() == original.phase()
            && self.row.peer_distance_seconds().to_bits() == original.distance().to_bits()
            && self.received.nanoseconds() == original.received_ns()
            && self.root == original.root_terms().map(f64::to_bits)
            && self.terms.half_delay_seconds().to_bits()
                == (original.root_terms()[0] / 2.0).to_bits()
            && self.terms.dispersion_seconds().to_bits() == original.root_terms()[1].to_bits()
            && self.terms.skew_seconds_per_second().to_bits() == (1.0_f64 / 64.0).to_bits()
    }

    /// Prepare one append on the original numerical owner without granting currentness.
    /// # Errors
    /// Preserve a Core preparation refusal as an incomplete controlled trial.
    fn prepare<'a>(
        &self,
        source: &'a mut FixtureConditionedSource,
        precision: f64,
        at: MonotonicNs,
    ) -> Result<PreparedFixtureConditionedAppend<'a>, Failure> {
        source
            .prepare_append(
                self.row,
                precision,
                self.received,
                self.through,
                at,
                self.terms,
            )
            .map_err(|_| Failure::Control)
    }
}

/// Construct one duration in the same invocation chart.
/// # Errors
/// Refuse a reversed or exhausted monotonic coordinate.
fn coordinate(origin: Instant, at: Instant) -> Result<MonotonicNs, Failure> {
    Ok(MonotonicNs::new(nanos(
        at.checked_duration_since(origin).ok_or(Failure::Deadline)?,
    )?))
}

/// Narrow a bounded original duration without saturating.
/// # Errors
/// Refuse a span outside the Core coordinate.
fn nanos(value: Duration) -> Result<u64, Failure> {
    u64::try_from(value.as_nanos()).map_err(|_| Failure::Deadline)
}

/// Compare both complete row populations using exact independent placement and value checks.
/// # Panics
/// Fail without displaying original timestamps or phase.
fn check_rows(rows: &[ExactObservationRow], inputs: &[Input]) {
    assert_eq!(rows.len(), inputs.len(), "changed Core population");
    for (actual, input) in rows.iter().zip(inputs) {
        let expected: ExactObservationRow = input.row;
        assert!(
            actual.context() == expected.context()
                && actual.observation_key() == expected.observation_key()
                && actual.reference_whole_ns() == expected.reference_whole_ns()
                && actual.reference_half() == expected.reference_half()
                && actual.corrected_phase_numerator() == expected.corrected_phase_numerator()
                && actual.peer_distance_seconds().to_bits()
                    == expected.peer_distance_seconds().to_bits(),
            "changed guarded Core row"
        );
    }
}

/// Compare the actual retained timing records after preparation or commit.
/// # Panics
/// Fail on lost, changed or renewed timing without printing coordinates.
fn check_contributors(stamps: &[FixtureContributor], inputs: &[Input]) {
    assert_eq!(stamps.len(), inputs.len(), "changed Core contributor count");
    for (stamp, input) in stamps.iter().zip(inputs) {
        assert!(
            stamp.key() == input.row.observation_key()
                && stamp.received_at() == input.received
                && stamp.valid_through() == input.through
                && stamp.half_delay_seconds().to_bits()
                    == input.terms.half_delay_seconds().to_bits(),
            "changed guarded Core contributor"
        );
    }
}

/// A private history owner. Its first two rows remain staging state.
/// Only the final gated operation may make the completed history observable.
pub(in crate::nts_ke_experiment) struct CoreDraft {
    /// Exclusive, actual Core history containing the private warmup.
    source: FixtureConditionedSource,
    /// Independent binding to the original Engine receipt allocations.
    witnesses: [Weak<ManagedProtectedHistory>; 3],
    /// Full expected population, including the third contributor.
    inputs: [Input; 3],
    /// Original chart origin, before acquisition.
    origin: Instant,
    /// Initial joint observation on that chart.
    terminal: MonotonicNs,
    /// Precision fixed before the closing decision.
    precision: f64,
    /// History admission at the actual final Core commit, even if projection is unavailable.
    admitted: Option<MonotonicNs>,
}

impl CoreDraft {
    /// Calculate the private warmup and original cutoffs before the late action.
    /// This obtains only original numerical inputs, not usable authority.
    /// # Errors
    /// Reject a missing mapping, bad coordinate or failed Core preparation.
    /// # Panics
    /// Fail if conversion lost any field from the original receipt calculations.
    pub(in crate::nts_ke_experiment) fn new<T>(
        prepared: &PreparedSeries<T>,
        context: &ManagedReceivingContext,
    ) -> Result<Self, Failure> {
        let lease: &FixtureMappingLease = context.fixture.as_ref().ok_or(Failure::Control)?;
        if !prepared.issuer.ptr_eq(&Arc::downgrade(&lease.owner))
            || prepared.revision != lease.revision
        {
            return Err(Failure::Control);
        }
        let state: MutexGuard<'_, FixtureMappingState> =
            lease.owner.state.try_lock().map_err(|_| Failure::Control)?;
        let mapping: &FixtureMapping = state
            .mapping
            .as_ref()
            .filter(|_| state.revision == Some(prepared.revision))
            .ok_or(Failure::Control)?;
        let bounds: [Duration; 3] = prepared
            .remaining(mapping, prepared.terminal, context.deadline)
            .map_err(|_| Failure::Control)?;
        drop(state);
        let origin: Instant = prepared.originals[0].history().run_context().origin;
        let terminal: MonotonicNs = coordinate(origin, prepared.terminal)?;
        // The other labels are the existing controlled fixture declaration.
        // The actual allocation/revision/context identities remain in PreparedSeries.
        let one: NonZeroU64 = NonZeroU64::MIN;
        let chart: DeclaredObservationContext =
            DeclaredObservationContext::new(one, one, one, one, prepared.revision, one);
        let inputs: [Input; 3] = [
            Input::new(&prepared.rows[0].0, chart, terminal, bounds[0])?,
            Input::new(&prepared.rows[1].0, chart, terminal, bounds[1])?,
            Input::new(&prepared.rows[2].0, chart, terminal, bounds[2])?,
        ];
        for (input, (original, _)) in inputs.iter().zip(&prepared.rows) {
            assert!(input.matches(original), "changed original Core input");
        }
        let mut source: FixtureConditionedSource =
            FixtureConditionedSource::new(chart, 3).map_err(|_| Failure::Control)?;
        for input in &inputs[..2] {
            input
                .prepare(&mut source, prepared.precision, terminal)?
                .commit_at(terminal, prepared.precision)
                .map_err(|_| Failure::Control)?;
        }
        Ok(Self {
            source,
            witnesses: prepared
                .rows
                .each_ref()
                .map(|(row, _)| row.exchange().clone()),
            inputs,
            origin,
            terminal,
            precision: prepared.precision,
            admitted: None,
        })
    }

    /// Keep the original Core preparation exclusively borrowed across the late action.
    /// # Errors
    /// Refuse an occupied draft or failed third preparation.
    /// # Panics
    /// Fail if the proposed population or timing differs from the original rows.
    pub(in crate::nts_ke_experiment) fn prepare(&mut self) -> Result<CoreCommit<'_>, Failure> {
        if self.admitted.is_some() {
            return Err(Failure::Control);
        }
        let append: PreparedFixtureConditionedAppend<'_> =
            self.inputs[2].prepare(&mut self.source, self.precision, self.terminal)?;
        check_rows(append.input_rows(), &self.inputs);
        check_contributors(append.contributors(), &self.inputs);
        Ok(CoreCommit {
            append,
            admitted: &mut self.admitted,
            original: &self.inputs,
            witnesses: &self.witnesses,
            origin: self.origin,
            precision: self.precision,
        })
    }

    /// Check the actual Core state and the historical Engine slot after consuming the attempt.
    /// The private warmup never becomes current history if publication refused.
    /// # Errors
    /// Reject missing committed data or exhausted controlled observations.
    /// # Panics
    /// Fail if the final mutation, exact rows, timing, fit or refusal disagrees with the trial.
    pub(in crate::nts_ke_experiment) fn inspect<T>(
        &self,
        result: Result<(), PublicationRefusal>,
        published: Option<&PublishedSeries<T>>,
        originally_occupied: bool,
    ) -> Result<(), Failure> {
        let count: usize = if result.is_ok() { 3 } else { 2 };
        let expected: &[Input] = &self.inputs[..count];
        let history: &ConditionedHistory = self.source.history();
        assert_eq!(history.sample_count(), count, "guarded Core count");
        assert_eq!(history.configured_minimum(), 3);
        assert_eq!(history.retained_prefix(), 0);
        assert_eq!(
            history.current_precision_seconds().map(f64::to_bits),
            Some(self.precision.to_bits()),
            "guarded Core precision"
        );
        assert_eq!(history.report().is_some(), result.is_ok());
        check_rows(history.original_rows(), expected);
        check_rows(history.decision_rows(), expected);
        let (stored, stamps, terms): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
            self.source
                .development_observation()
                .ok_or(Failure::Control)?;
        check_contributors(stamps, expected);
        let newest: Input = expected[count - 1];
        assert!(
            terms.half_delay_seconds().to_bits() == newest.terms.half_delay_seconds().to_bits()
                && terms.dispersion_seconds().to_bits()
                    == newest.terms.dispersion_seconds().to_bits()
                && terms.skew_seconds_per_second().to_bits()
                    == newest.terms.skew_seconds_per_second().to_bits(),
            "changed Core projection terms"
        );
        if let Some(at) = self.admitted {
            assert!(result.is_ok());
            let batch: &PublishedSeries<T> = published.ok_or(Failure::Control)?;
            assert!(
                at == stored && at == coordinate(self.origin, batch.at)?,
                "changed admitted Core time"
            );
            self.inspect_projection(newest, at)?;
        } else {
            assert!(
                result.is_err()
                    && published.is_some() == originally_occupied
                    && stored == self.terminal,
                "refused guarded Core commit changed publication"
            );
        }
        Ok(())
    }

    /// Observe the real fitted and eligibility consumers at original boundaries.
    /// The artificial large phase is not a usable raw anchor.
    /// # Errors
    /// Reject a missing fitted result or exhausted coordinate.
    /// # Panics
    /// Reject disagreement with admitted time and original lifetimes.
    fn inspect_projection(&self, newest: Input, at: MonotonicNs) -> Result<(), Failure> {
        let horizon: MonotonicDurationNs = MonotonicNs::new(u64::MAX)
            .duration_since(MonotonicNs::new(0))
            .map_err(|_| Failure::Deadline)?;
        let fitted: time_core::ConditionedProjection<'_> = self
            .source
            .history()
            .project(newest.row.context(), at, horizon)
            .map_err(|_| Failure::Control)?;
        assert!(
            fitted.projected_at() == at,
            "changed fit projection instant"
        );
        if at > self.terminal {
            let before: MonotonicNs =
                MonotonicNs::new(at.nanoseconds().checked_sub(1).ok_or(Failure::Deadline)?);
            assert_eq!(
                self.source
                    .project_latest(&newest.row, before, horizon)
                    .err(),
                Some(FixtureConditionedError::Chronology)
            );
        }
        assert_eq!(
            self.source.project_latest(&newest.row, at, horizon).err(),
            Some(FixtureConditionedError::Enclosure(
                FixtureEnclosureError::Unrepresentable
            ))
        );
        let earliest: MonotonicNs = self
            .inputs
            .iter()
            .map(|input| input.through)
            .min()
            .ok_or(Failure::Control)?;
        let expired: MonotonicNs = MonotonicNs::new(
            earliest
                .nanoseconds()
                .checked_add(1)
                .ok_or(Failure::Deadline)?,
        );
        assert_eq!(
            self.source
                .project_latest(&newest.row, expired, horizon)
                .err(),
            Some(FixtureConditionedError::Expired)
        );
        Ok(())
    }
}

/// A consuming Core append and the draft's publication marker.
/// Only the original guarded Engine operation can reach the effect.
#[must_use = "commit the original proposal under its gates or discard it"]
pub(in crate::nts_ke_experiment) struct CoreCommit<'a> {
    /// The actual prepared third observation and all its contributors.
    append: PreparedFixtureConditionedAppend<'a>,
    /// Distinct marker owned by the same private draft.
    admitted: &'a mut Option<MonotonicNs>,
    /// Original bound rows and exact cutoff values.
    original: &'a [Input; 3],
    /// Original allocation witnesses in acquisition order.
    witnesses: &'a [Weak<ManagedProtectedHistory>; 3],
    /// Original invocation origin.
    origin: Instant,
    /// Bound Core precision.
    precision: f64,
}

impl CoreCommit<'_> {
    /// Consume the original Core proposal during the actual final Engine gate.
    /// A failed receiving guard never calls the Core consumer.
    /// # Errors
    /// Keep a typed receiving refusal distinct from unexpected fixture/Core failure.
    pub(in crate::nts_ke_experiment) fn publish<T>(
        self,
        series: PreparedSeries<T>,
        context: &ManagedReceivingContext,
        power: &ActivePower<'_>,
        observe: impl FnOnce() -> (Instant, f64),
        after_commit: impl FnOnce(),
        slot: &mut Option<PublishedSeries<T>>,
    ) -> Result<Result<(), PublicationRefusal>, Failure> {
        let outcome: Result<Result<Result<(), PublicationRefusal>, Failure>, PublicationRefusal> =
            series.with_current_publication(
                context,
                power,
                observe,
                |batch: PublishedSeries<T>| {
                    if slot.is_some() {
                        return Ok(Err(PublicationRefusal::Occupied));
                    }
                    let at: MonotonicNs = coordinate(self.origin, batch.at)?;
                    for (index, (row, _)) in batch.rows.iter().enumerate() {
                        let bound: MonotonicNs = MonotonicNs::new(
                            at.nanoseconds()
                                .checked_add(nanos(batch.remaining[index])?)
                                .ok_or(Failure::Deadline)?,
                        );
                        if !self.witnesses[index].ptr_eq(row.exchange())
                            || !self.original[index].matches(row)
                            || bound != self.original[index].through
                        {
                            return Err(Failure::Control);
                        }
                    }
                    self.append
                        .commit_at(at, self.precision)
                        .map_err(|_| Failure::Control)?;
                    *self.admitted = Some(at);
                    *slot = Some(batch);
                    // Observe the actual committed mutation while the original gates are held.
                    after_commit();
                    Ok(Ok(()))
                },
            );
        match outcome {
            Ok(result) => result,
            Err(reason) => Ok(Err(reason)),
        }
    }
}
