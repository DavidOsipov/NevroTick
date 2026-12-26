// SPDX-License-Identifier: GPL-2.0-only
//! Controlled conditioned-history consumer exercised in the canonical Engine tests.
//! This draft has no clock authority of its own. It becomes historical committed
//! state only during the original Engine publication decision.

use std::num::NonZeroU64;
use std::sync::{Arc, MutexGuard, Weak};
use std::time::{Duration, Instant};

use time_core::{
    ConditionedHistory, DeclaredObservationContext, ExactObservationRow, FixtureConditionedError,
    FixtureConditionedSource, FixtureConditionedView, FixtureContributor, FixtureEnclosureError,
    FixtureInterval, FixtureProjectionTerms, PreparedFixtureConditionedAppend,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

use super::{
    ActivePower, FixtureMapping, FixtureMappingLease, FixtureMappingState, ManagedProtectedHistory,
    ManagedReceivingContext, PreparedSeries, PublicationRefusal, PublishedSeries,
    SeriesMeasurement,
};
use crate::{SoftwareClock, nts_ke_experiment::Failure};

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

/// Independent numerical expectation selected by the controlled trial driver.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::nts_ke_experiment) enum ProjectionCase {
    /// Retain the displaced phase and peer-only observations.
    Baseline,
    /// The middle authenticated response adds both advertised root terms.
    AdvertisedMiddle,
    /// The newest response has distinct root terms and a representable raw interval.
    AdvertisedNewest,
}

/// Observe the actual second-row warmup before the third append changes its
/// projection terms. Reconstruct independent rounded expectations from the
/// original wall captures and the literal authenticated middle response.
/// # Errors
/// Reject absent or incomplete Core warmup state.
/// # Panics
/// Fail on a changed middle input or loss of either advertised root term.
fn check_advertised_warmup(
    source: &FixtureConditionedSource,
    original: &ManagedProtectedHistory,
) -> Result<(), Failure> {
    // The era-zero trial's wall difference is bounded by 2^32 seconds. At
    // that scale the allowance below covers several rounded operations,
    // while omission of either Q16 contribution changes thousands of seconds.
    const ROUNDING_ALLOWANCE: f64 = 1.0 / 1_024.0;
    const ERA_SECONDS: f64 = 4_294_967_296.0;
    let [send, _, receive]: [SoftwareClock; 3] = original.history().captures();
    let local: f64 = receive.utc().duration_since(send.utc()).map_or_else(
        |error: std::time::SystemTimeError| -> f64 { -error.duration().as_secs_f64() },
        |span: Duration| -> f64 { span.as_secs_f64() },
    );
    assert!(local.abs() <= ERA_SECONDS, "unexpected middle wall span");
    let server: f64 = 286_331_153.0 + f64::from(0x1111_1111_u32) / ERA_SECONDS;
    let precision: f64 = 513.0 / 524_288.0;
    let peer_delay: f64 = (local - server).abs().max(precision);
    let peer_dispersion: f64 = 1.0 / 256.0 + local.abs() / 64.0;
    let peer_distance: f64 = peer_delay / 2.0 + peer_dispersion;
    let root_half_delay: f64 = f64::midpoint(peer_delay, f64::from(0xcafe_4321_u32) / 65_536.0);
    let root_dispersion: f64 = peer_dispersion + f64::from(0xa0b0_9080_u32) / 65_536.0;
    let [_, middle]: &[ExactObservationRow] = source.history().original_rows() else {
        return Err(Failure::Control);
    };
    let (_, stamps, terms): (MonotonicNs, &[FixtureContributor], FixtureProjectionTerms) =
        source.committed_timing().ok_or(Failure::Control)?;
    let [_, contributor]: &[FixtureContributor] = stamps else {
        return Err(Failure::Control);
    };
    assert!(
        (middle.peer_distance_seconds() - peer_distance).abs() <= ROUNDING_ALLOWANCE
            && (contributor.half_delay_seconds() - root_half_delay).abs() <= ROUNDING_ALLOWANCE
            && (terms.half_delay_seconds() - root_half_delay).abs() <= ROUNDING_ALLOWANCE
            && (terms.dispersion_seconds() - root_dispersion).abs() <= ROUNDING_ALLOWANCE,
        "advertised middle warmup differs from independent wall and wire claims"
    );
    Ok(())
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
    /// The independently selected controlled numerical expectation.
    projection_case: ProjectionCase,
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
        projection_case: ProjectionCase,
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
            .filter(|_: &&FixtureMapping| -> bool { state.revision == Some(prepared.revision) })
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
        if projection_case == ProjectionCase::AdvertisedMiddle {
            check_advertised_warmup(&source, &prepared.originals[1])?;
        }
        Ok(Self {
            source,
            witnesses: prepared.rows.each_ref().map(
                |row: &(SeriesMeasurement, T)| -> Weak<ManagedProtectedHistory> {
                    Weak::clone(row.0.exchange())
                },
            ),
            inputs,
            projection_case,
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
        expected_revision: NonZeroU64,
    ) -> Result<(), Failure> {
        // The issuing script selects revision seven for the distinct newest-root
        // trial. Every other controlled context label remains one.
        let mapping: u64 = match self.projection_case {
            ProjectionCase::AdvertisedNewest => 7,
            ProjectionCase::Baseline | ProjectionCase::AdvertisedMiddle => 1,
        };
        assert_eq!(expected_revision.get(), mapping);
        let count: usize = if result.is_ok() { 3 } else { 2 };
        let expected: &[Input] = &self.inputs[..count];
        let history: &ConditionedHistory = self.source.history();
        let one: NonZeroU64 = NonZeroU64::MIN;
        let expected_context: DeclaredObservationContext =
            DeclaredObservationContext::new(one, one, one, one, expected_revision, one);
        assert!(
            history.context() == expected_context,
            "changed retained context"
        );
        for row in history
            .original_rows()
            .iter()
            .chain(history.decision_rows())
        {
            let actual: DeclaredObservationContext = row.context();
            assert_eq!(actual.clock_generation(), one);
            assert_eq!(actual.mapping_generation(), expected_revision);
            assert!(
                actual == expected_context,
                "changed retained mapping revision"
            );
        }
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
            self.source.committed_timing().ok_or(Failure::Control)?;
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
            self.inspect_projection(newest, at, expected_revision)?;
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
    /// The original displaced phase refuses. The separate constant-phase case
    /// must project its actual authenticated newest root terms.
    /// # Errors
    /// Reject a missing fitted result or exhausted coordinate.
    /// # Panics
    /// Reject disagreement with admitted time and original lifetimes.
    fn inspect_projection(
        &self,
        newest: Input,
        at: MonotonicNs,
        expected_revision: NonZeroU64,
    ) -> Result<(), Failure> {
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
        let actual: DeclaredObservationContext = fitted.newest_row().context();
        assert_eq!(actual.clock_generation(), NonZeroU64::MIN);
        assert_eq!(actual.mapping_generation(), expected_revision);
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
        match self.projection_case {
            ProjectionCase::AdvertisedNewest => {
                let view: FixtureConditionedView<'_> = self
                    .source
                    .project_latest(&newest.row, at, horizon)
                    .map_err(|_| Failure::Control)?;
                let actual: DeclaredObservationContext = view.fit().newest_row().context();
                assert_eq!(actual.clock_generation(), NonZeroU64::MIN);
                assert_eq!(actual.mapping_generation(), expected_revision);
                check_newest_projection(&view, &newest.row, at, 64);
            }
            ProjectionCase::Baseline | ProjectionCase::AdvertisedMiddle => {
                // One Q33 tick equals one billion phase-numerator units. The
                // actual newest row's signed shift cannot be rescued even by
                // the largest possible residual endpoint on the i64 lattice.
                assert!(
                    fitted
                        .newest_row()
                        .corrected_phase_numerator()
                        .div_euclid(1_000_000_000)
                        <= -(1_i128 << 64),
                    "old phase no longer establishes an unrepresentable raw interval"
                );
                assert_eq!(
                    self.source.project_latest(&newest.row, at, horizon).err(),
                    Some(FixtureConditionedError::Enclosure(
                        FixtureEnclosureError::Unrepresentable
                    ))
                );
            }
        }
        let earliest: MonotonicNs = self
            .inputs
            .iter()
            .map(|input: &Input| -> MonotonicNs { input.through })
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

/// Observe the actual successful raw enclosure against the independently fixed
/// exchange and quality literals. The original midpoint determines elapsed age.
/// # Panics
/// Fail on peer/root substitution, changed phase/rate or inaccurate endpoints.
pub(in crate::nts_ke_experiment) fn check_newest_projection(
    view: &FixtureConditionedView<'_>,
    newest: &ExactObservationRow,
    at: MonotonicNs,
    skew_denominator: u32,
) {
    const Q33: i128 = 1_i128 << 33;
    const NANOS_PER_SECOND: i128 = 1_000_000_000;
    const RECEIVE: i128 = 0x2233_4455_6677_8899;
    const TRANSMIT: i128 = 0x3344_5566_7788_99aa;
    const WALL_NTP_SECONDS: i128 = 716_950_750;
    // Thirty-two ulps allow bounded outward rounding at the radius magnitude.
    const ENDPOINT_ALLOWANCE: i128 = 32 * 256;

    // The fixed wall readings equal WALL_NTP_SECONDS within the same era
    // as the server stamps, so the era terms cancel. The three identical
    // peer midpoints give the exact constant phase and therefore zero fitted rate.
    let center: i128 = RECEIVE + TRANSMIT - WALL_NTP_SECONDS * Q33;
    assert!(
        newest.corrected_phase_numerator() == center * NANOS_PER_SECOND,
        "constant phase anchor changed"
    );
    assert_eq!(
        view.fit().report().frequency_ratio().value().to_bits(),
        0.0_f64.to_bits(),
        "constant phase rate changed"
    );
    assert_eq!(view.fit().projected_at(), at);
    // Raw absolute round-trip is the server's Q32 span, since local wall elapsed
    // is zero. Its rounded half delay plus 4 s (8 s advertised delay / 2),
    // and 16 + 1/256 s dispersion, give these independently calculated bits.
    let terms: FixtureProjectionTerms = view.terms();
    assert_eq!(
        newest.peer_distance_seconds().to_bits(),
        0x41a1_1111_1113_1111
    );
    assert_eq!(terms.half_delay_seconds().to_bits(), 0x41a1_1111_1911_1111);
    assert_eq!(
        terms.dispersion_seconds().to_bits(),
        (16.0_f64 + 1.0 / 256.0).to_bits()
    );
    assert_eq!(
        terms.skew_seconds_per_second().to_bits(),
        (1.0 / f64::from(skew_denominator)).to_bits()
    );

    // At this magnitude one binary64 ulp is 256 Q33 ticks; nearest rounding of
    // the peer half-delay removes 17 ticks. Both additions are exact in Q33.
    // The independently expected radius adds elapsed times the independently declared skew.
    let base: i128 = TRANSMIT - RECEIVE - 17 + 20 * Q33 + Q33 / 256;
    let reference_twice: i128 =
        i128::from(newest.reference_whole_ns()) * 2 + i128::from(newest.reference_half());
    let elapsed_twice: i128 = i128::from(at.nanoseconds()) * 2 - reference_twice;
    assert!((0..=2 * NANOS_PER_SECOND).contains(&elapsed_twice));
    let denominator: i128 = 2 * i128::from(skew_denominator) * NANOS_PER_SECOND;
    let growth: i128 = (elapsed_twice * Q33 + denominator - 1) / denominator;
    let radius: i128 = base + growth;
    let interval: &FixtureInterval = view.interval();
    let lower: i128 = i128::from(interval.lower());
    let upper: i128 = i128::from(interval.upper());
    // Outward arithmetic may enlarge each endpoint. Thirty-two ulps at the
    // radius magnitude allow this bounded rounding while separating the missing
    // 4 s half-delay and 16 s dispersion (billions of Q33 ticks) independently.
    assert!(
        (0..=ENDPOINT_ALLOWANCE).contains(&(center - radius - lower)),
        "changed lower root enclosure"
    );
    assert!(
        (0..=ENDPOINT_ALLOWANCE).contains(&(upper - center - radius)),
        "changed upper root enclosure"
    );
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
                |batch: PublishedSeries<T>| -> Result<Result<(), PublicationRefusal>, Failure> {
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
