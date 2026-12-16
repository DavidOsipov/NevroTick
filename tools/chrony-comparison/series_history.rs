// SPDX-License-Identifier: GPL-2.0-only
//! C91 and C94. Replay two three-row publications with distinct limiting observations.
//! Only for the isolated conditioned_fit test after independent record admission.
//! No production clock, correction, mapping or trust is asserted here.

#![forbid(unsafe_code)]

use std::num::NonZeroU64;

use time_core::{
    ConditionedHistory, ConditionedHistoryError, ConditionedHistoryReport, ConditionedProjection,
    ConditionedSelectionStop, DeclaredObservationContext, ExactObservationRow,
    FixtureConditionedError, FixtureConditionedSource, FixtureEnclosureError,
    FixtureProjectionTerms, PreparedFixtureConditionedAppend,
};
use time_domain::{MonotonicDurationNs, MonotonicNs};

use super::{TestResult, horizon, phase, phase_error, report_counts, report_enclosures, snapshot};

/// Each series has three fixed records and its own six-word publication footer.
/// The independently admitted bounds belong to that series only.
#[derive(Clone, Copy)]
struct Replay {
    /// Three rows, guarded publication, exclusive ends and inclusive cutoffs.
    trace: &'static [u8; 672],
    /// Seven exact scalar brackets at each of two precisions.
    targets: &'static [u8; 224],
    /// Independent brackets after a change to both retained and incoming weights.
    reweighted: &'static [u8; 112],
    /// Select the predeclared acceptance boundary or trailing receive boundary.
    acceptance: bool,
}

/// Distinct publication clocks. Both profiles supply their own original pairs.
const REPLAYS: [Replay; 2] = [
    Replay {
        trace: include_bytes!("series.observations"),
        targets: include_bytes!("series.targets"),
        reweighted: include_bytes!("series.reweighted"),
        acceptance: true,
    },
    Replay {
        trace: include_bytes!("receive.observations"),
        targets: include_bytes!("receive.targets"),
        reweighted: include_bytes!("receive.reweighted"),
        acceptance: false,
    },
];
/// Only the separate advertised trial changes the middle receive-limited reply.
/// Bind this choice before reading either trace. Never infer it from their distances.
const ADVERTISED_RECEIVE: bool = false;
/// Independently declared current precision in seconds.
const CURRENT: f64 = 1.0 / 2048.0;
/// Explicitly distinguish the two warmup rows from the final publication.
const PRIOR: f64 = 1.0 / 4096.0;

/// Keep the chosen preparation and its numerical expectations together.
#[derive(Clone, Copy)]
enum Trial {
    /// Publish the initial preparation.
    Original,
    /// Change one bit even if the weights remain identical.
    Adjacent,
    /// Force an observable refit at a fixture-only precision.
    Reweighted,
}

impl Trial {
    /// Supply the predeclared precision in seconds for this trial.
    const fn precision(self) -> f64 {
        match self {
            Self::Original => CURRENT,
            Self::Adjacent => CURRENT.next_up(),
            Self::Reweighted => 1.0 / 16_777_216.0,
        }
    }
}

/// Keep each original row paired with its trailing receive and root terms.
#[derive(Clone, Copy)]
struct Input {
    /// Converted candidate consumed by Core.
    row: ExactObservationRow,
    /// Literal record position, checked against the original exchange key.
    serial: u64,
    /// Sum of the two leading readings, independent of the encoded midpoint.
    reference_half_ticks: u64,
    /// Exact peer distance bytes before conversion to a row weight.
    original_peer: &'static [u8; 8],
    /// Signed numerator bytes from the published record, independent of row construction.
    original_phase: &'static [u8; 16],
    /// Trailing receive on the original invocation chart.
    received: MonotonicNs,
    /// Inclusive cutoff on that same chart.
    through: MonotonicNs,
    /// Common processing time of the three-receipt decision.
    terminal: MonotonicNs,
    /// Actual fourth reading at publication, possibly later than processing.
    closing: MonotonicNs,
    /// Anchor-specific delay, dispersion and declared skew.
    terms: FixtureProjectionTerms,
}

/// Read one word from a fixed record.
/// # Errors
/// Reject a short field.
fn word(bytes: &[u8]) -> TestResult<u64> {
    Ok(u64::from_le_bytes(bytes.try_into()?))
}

/// Check all six fixture labels independently of row construction.
/// # Panics
/// Reject a changed declaration without displaying the chart.
fn check_chart(context: DeclaredObservationContext) {
    let labels: [NonZeroU64; 6] = [
        context.logical_source(),
        context.configuration_generation(),
        context.association_generation(),
        context.clock_generation(),
        context.mapping_generation(),
        context.path_generation(),
    ];
    assert!(labels == [NonZeroU64::MIN; 6], "changed observation chart");
}

/// Decode the two distance equations and bind their difference to the selected wire terms.
/// The peer supplies the fit weight. Only root terms enter the projection.
/// # Errors
/// Refuse altered or crossed components without printing observations.
fn distances(data: &[u8; 208], advertised: bool) -> TestResult<(f64, FixtureProjectionTerms)> {
    let local: f64 = f64::from_bits(word(&data[136..144])?);
    let raw: f64 = f64::from_bits(word(&data[144..152])?);
    let precision: f64 = if advertised {
        513.0 / 524_288.0
    } else {
        1_025.0 / 1_024.0
    };
    let peer_delay: f64 = f64::from_bits(word(&data[160..168])?);
    let peer_dispersion: f64 = f64::from_bits(word(&data[168..176])?);
    let peer: f64 = f64::from_bits(word(&data[176..184])?);
    let delay: f64 = f64::from_bits(word(&data[184..192])?);
    let dispersion: f64 = f64::from_bits(word(&data[192..200])?);
    let root: f64 = f64::from_bits(word(&data[200..208])?);
    let (delay_bits, dispersion_bits): (u32, u32) = if advertised {
        (0xcafe_4321, 0xa0b0_9080)
    } else {
        (0, 0)
    };
    if !local.is_finite()
        || !raw.is_finite()
        || word(&data[152..160])? != precision.to_bits()
        || peer_delay.to_bits() != raw.abs().max(precision).to_bits()
        || peer_dispersion.to_bits() != (precision.max(1.0 / 256.0) + local.abs() / 64.0).to_bits()
        || ![peer_delay, peer_dispersion, peer, delay, dispersion, root]
            .into_iter()
            .all(|value: f64| value.is_finite() && value > 0.0)
        || peer.to_bits() != (peer_delay / 2.0 + peer_dispersion).to_bits()
        || root.to_bits() != (delay / 2.0 + dispersion).to_bits()
        || delay.to_bits() != (peer_delay + f64::from(delay_bits) / 65_536.0).to_bits()
        || dispersion.to_bits()
            != (peer_dispersion + f64::from(dispersion_bits) / 65_536.0).to_bits()
        || (advertised && root <= peer)
    {
        return Err("inconsistent published distances".into());
    }
    Ok((
        peer,
        FixtureProjectionTerms::new(delay / 2.0, dispersion, 1.0 / 64.0)?,
    ))
}

/// Challenge the Core decoder directly after independent admission of a healthy row.
/// # Panics
/// Fail on acceptance of a crossed distance, a complete exchange of the two
/// internally consistent triples, a changed component or the wrong declaration.
fn check_advertised_middle(data: &[u8; 208]) {
    assert!(distances(data, false).is_err(), "missing advertised terms");
    for offset in [160, 168, 176, 184, 192, 200] {
        let mut changed: [u8; 208] = *data;
        changed[offset] ^= 1;
        assert!(distances(&changed, true).is_err(), "changed distance input");
    }
    for start in [160, 176] {
        let mut changed: [u8; 208] = *data;
        let (peer, root): (&mut [u8], &mut [u8]) = changed.split_at_mut(184);
        peer[start..].swap_with_slice(&mut root[start - 160..]);
        assert!(
            distances(&changed, true).is_err(),
            "exchanged distance inputs"
        );
    }
}

impl Input {
    /// Consume the independently checked representation in observation order.
    /// # Errors
    /// Reject missing identities, invalid inputs or exhausted expiry arithmetic.
    /// # Panics
    /// Fail on a crossed association, key, reference or age.
    fn read(
        data: &'static [u8; 208],
        serial: u64,
        closing: u64,
        through: u64,
        advertised: bool,
    ) -> TestResult<Self> {
        let key: NonZeroU64 = NonZeroU64::new(word(&data[..8])?).ok_or("missing serial")?;
        let association: NonZeroU64 =
            NonZeroU64::new(word(&data[8..16])?).ok_or("missing association")?;
        let one: NonZeroU64 = NonZeroU64::MIN;
        assert!(key.get() == serial && association == one, "crossed record");
        let context: DeclaredObservationContext =
            DeclaredObservationContext::new(one, one, association, one, one, one);
        let midpoint: u64 = word(&data[32..40])?;
        let reference_half_ticks: u64 = word(&data[16..24])?
            .checked_add(word(&data[24..32])?)
            .ok_or("unrepresentable midpoint")?;
        assert!(reference_half_ticks == midpoint, "invalid midpoint");
        let trailing: u64 = word(&data[40..48])?;
        let terminal: u64 = word(&data[72..80])?;
        assert!(terminal <= closing && closing <= through);
        assert!(
            terminal.checked_sub(trailing) == Some(word(&data[104..112])?),
            "changed observation age"
        );
        let numerator: i128 = i128::from_le_bytes(data[112..128].try_into()?);
        let (peer, terms): (f64, FixtureProjectionTerms) = distances(data, advertised)?;
        Ok(Self {
            row: ExactObservationRow::new(
                context,
                key,
                midpoint / 2,
                midpoint % 2 == 1,
                numerator,
                peer,
            )?,
            serial,
            reference_half_ticks,
            original_peer: data[176..184].try_into()?,
            original_phase: data[112..128].try_into()?,
            received: MonotonicNs::new(trailing),
            through: MonotonicNs::new(through),
            terminal: MonotonicNs::new(terminal),
            closing: MonotonicNs::new(closing),
            terms,
        })
    }

    /// A common shift cancels from every relative fit. Check the absolute
    /// phase against the original little-endian bytes at each handoff.
    /// # Panics
    /// Reject any changed bit without printing either date-sensitive value.
    fn check_phase(&self, actual: &ExactObservationRow) {
        assert!(
            actual
                .corrected_phase_numerator()
                .to_le_bytes()
                .eq(self.original_phase),
            "changed absolute phase"
        );
    }

    /// Compare each Core handoff with the record and fixed fixture declaration.
    /// # Panics
    /// Reject changed identity, reference, weight or signed phase without values.
    fn check_row(&self, actual: &ExactObservationRow) {
        assert!(
            actual.observation_key().get() == self.serial,
            "changed observation serial"
        );
        check_chart(actual.context());
        // A whole u64 timestamp plus a half tick needs at most 65 bits.
        let ticks: u128 =
            u128::from(actual.reference_whole_ns()) * 2 + u128::from(actual.reference_half());
        assert!(
            ticks == u128::from(self.reference_half_ticks),
            "changed exact reference"
        );
        assert!(
            actual
                .peer_distance_seconds()
                .to_le_bytes()
                .eq(self.original_peer),
            "changed peer distance"
        );
        self.check_phase(actual);
    }

    /// Stage exactly this input on the current owner, preserving typed refusal.
    /// # Errors
    /// Propagate the original chronology, numerical or contributor error.
    fn prepare<'a>(
        &self,
        owner: &'a mut FixtureConditionedSource,
        at: MonotonicNs,
        precision: f64,
    ) -> Result<PreparedFixtureConditionedAppend<'a>, FixtureConditionedError> {
        owner.prepare_append(
            self.row,
            precision,
            self.received,
            self.through,
            at,
            self.terms,
        )
    }
}

/// Carry each published cutoff to the corresponding Core contributor.
/// # Errors
/// Reject unavailable coordinates or overflowing original allowances.
/// # Panics
/// Reject a changed timestamp, crossed contributor or renewed lifetime.
fn observations(replay: Replay) -> TestResult<[Input; 3]> {
    let trace: &'static [u8; 672] = replay.trace;
    let closing: u64 = word(&trace[624..632])?;
    let job: u64 = word(&trace[632..640])?;
    let mapping: u64 = word(&trace[640..648])?;
    let last: u64 = job.min(mapping).checked_sub(1).ok_or("empty lifetime")?;
    let read = |serial: u64, bytes: &'static [u8], cutoff: &[u8]| -> TestResult<Input> {
        let advertised: bool = ADVERTISED_RECEIVE && !replay.acceptance && serial == 2;
        let data: &[u8; 208] = bytes.try_into()?;
        let row: Input = Input::read(data, serial, closing, word(cutoff)?, advertised)?;
        if advertised {
            check_advertised_middle(data);
        }
        row.check_row(&row.row);
        let accepted: u64 = word(&bytes[48..56])?;
        let delay: u64 = if replay.acceptance {
            2_000_000_000
        } else {
            1_000_000_000
        };
        let receive: u64 = row
            .received
            .nanoseconds()
            .checked_add(delay)
            .ok_or("receive end")?;
        let accept: u64 = accepted.checked_add(1_000_000_000).ok_or("accept end")?;
        assert!(
            row.through.nanoseconds() == receive.min(accept).min(last),
            "changed contributor cutoff"
        );
        if serial == 1 {
            assert!(
                closing == if replay.acceptance { accept } else { receive },
                "changed limit observation"
            );
            assert!(receive != accept, "indistinguishable age limits");
        }
        Ok(row)
    };
    let first: Input = read(1, &trace[..208], &trace[648..656])?;
    let middle: Input = read(2, &trace[208..416], &trace[656..664])?;
    let last: Input = read(3, &trace[416..624], &trace[664..])?;
    assert!(first.terminal == middle.terminal && first.terminal == last.terminal);
    assert_eq!(first.terminal == first.closing, replay.acceptance);
    assert!(first.through == first.closing, "changed first cutoff");
    assert!(first.through < middle.through && middle.through < last.through);
    Ok([first, middle, last])
}

/// Compare the entire warmup or fitted population in original record order.
/// # Panics
/// Reject missing, extra or changed rows without displaying their contents.
fn check_rows(actual: &[ExactObservationRow], rows: &[Input]) {
    assert_eq!(actual.len(), rows.len());
    for (observed, input) in actual.iter().zip(rows) {
        input.check_row(observed);
    }
    let expected: Vec<ExactObservationRow> = rows.iter().map(|input: &Input| input.row).collect();
    assert!(
        snapshot(actual).eq(&snapshot(&expected)),
        "changed row data"
    );
}

/// Inspect both populations, including original context, precision and row bits.
/// # Panics
/// Fail on any partial publication without printing date-sensitive row data.
fn population(owner: &FixtureConditionedSource, rows: &[Input], precision: f64) {
    let history: &ConditionedHistory = owner.history();
    assert_eq!(history.configured_minimum(), 3);
    check_chart(history.context());
    assert_eq!(history.sample_count(), rows.len());
    assert_eq!(history.retained_prefix(), 0);
    assert!(
        history.current_precision_seconds().map(f64::to_bits) == Some(precision.to_bits()),
        "changed precision"
    );
    check_rows(history.decision_rows(), rows);
    check_rows(history.original_rows(), rows);
    assert_eq!(history.report().is_some(), rows.len() == 3);
}

/// Publish two original warmup observations at the genuine joint instant.
/// # Errors
/// Propagate an unexpected constructor, preparation or publication refusal.
fn warm(rows: &[Input; 3]) -> TestResult<FixtureConditionedSource> {
    let mut owner: FixtureConditionedSource =
        FixtureConditionedSource::new(rows[0].row.context(), 3)?;
    for (index, row) in rows[..2].iter().enumerate() {
        let pending: PreparedFixtureConditionedAppend<'_> =
            row.prepare(&mut owner, row.terminal, PRIOR)?;
        inspect(&pending, &rows[..=index]);
        pending.commit_at(row.terminal, PRIOR)?;
        population(&owner, &rows[..=index], PRIOR);
    }
    Ok(owner)
}

/// Check the full proposed numerical and timing population before consumption.
/// # Panics
/// Reject any renewal, substitution or lost contributor.
fn inspect(pending: &PreparedFixtureConditionedAppend<'_>, rows: &[Input]) {
    check_rows(pending.input_rows(), rows);
    assert_eq!(pending.contributors().len(), rows.len());
    for (stamp, input) in pending.contributors().iter().zip(rows) {
        assert!(
            stamp.key().get() == input.serial,
            "changed contributor serial"
        );
        assert!(
            stamp.received_at() == input.received,
            "changed receive time"
        );
        assert!(stamp.valid_through() == input.through, "changed cutoff");
        assert!(
            stamp.half_delay_seconds().to_bits() == input.terms.half_delay_seconds().to_bits(),
            "changed contributor delay"
        );
    }
}

/// Preserve all point and enclosure bits so a refusal cannot silently refit.
type Fields = [[u64; 4]; 5];

/// Inspect the three committed rows and their report without projecting again.
/// # Errors
/// Reject a missing report.
/// # Panics
/// Require the original population, precision, counts and stopping decision.
fn committed_fields(
    owner: &FixtureConditionedSource,
    rows: &[Input; 3],
    precision: f64,
) -> TestResult<Fields> {
    population(owner, rows, precision);
    let report: &ConditionedHistoryReport = owner.history().report().ok_or("missing fit")?;
    assert!(
        report_counts(report) == [0, 3, 0, 3, 3, 3, 0, 1]
            && report.stop() == ConditionedSelectionStop::RunsPassed,
        "changed fit decision"
    );
    Ok(report_enclosures(report))
}

/// Check one actual decision against exact normal-equation and projection targets.
/// # Errors
/// Propagate missing outputs or unrepresentable horizon arithmetic.
/// # Panics
/// Reject a different population, decision, scalar enclosure or raw range outcome.
fn fitted(
    owner: &FixtureConditionedSource,
    rows: &[Input; 3],
    replay: Replay,
    trial: Trial,
) -> TestResult<Fields> {
    let precision: f64 = trial.precision();
    let fields: Fields = committed_fields(owner, rows, precision)?;
    let history: &ConditionedHistory = owner.history();
    let last: Input = rows[2];
    let span: MonotonicDurationNs = horizon(
        last.closing
            .nanoseconds()
            .checked_sub(last.reference_half_ticks / 2)
            .ok_or("negative horizon")?,
    )?;
    let projection: ConditionedProjection<'_> =
        history.project(history.context(), last.closing, span)?;
    last.check_row(projection.newest_row());
    assert!(
        projection.projected_at() == last.closing,
        "changed projection time"
    );
    let ticks: u128 = (u128::from(last.closing.nanoseconds()) * 2)
        .checked_sub(u128::from(last.reference_half_ticks))
        .ok_or("negative elapsed interval")?;
    assert!(
        projection.elapsed().numerator_magnitude() == ticks,
        "changed elapsed half ticks"
    );
    assert_eq!(projection.elapsed().denominator().get(), 2_000_000_000);
    let projected: [[f64; 4]; 2] = [
        phase(projection.phase_correction_seconds()),
        phase_error(projection.phase_standard_error()),
    ];
    let original: &[u8] = &replay.targets[..112];
    let targets: &[u8] = match trial {
        Trial::Original => original,
        Trial::Adjacent => &replay.targets[112..],
        Trial::Reweighted => replay.reweighted,
    };
    let (pairs, tail): (&[[u8; 16]], &[u8]) = targets.as_chunks();
    assert!(tail.is_empty(), "incomplete numerical bracket");
    assert_eq!(pairs.len(), 7);
    for ((scalar, expected), old) in fields
        .map(|bits: [u64; 4]| bits.map(f64::from_bits))
        .into_iter()
        .chain(projected)
        .zip(pairs)
        .zip(original.as_chunks::<16>().0)
    {
        let [point, low, high, error]: [f64; 4] = scalar;
        let floor: f64 = f64::from_bits(word(&expected[..8])?);
        let ceil: f64 = f64::from_bits(word(&expected[8..])?);
        assert!(scalar.iter().all(|v: &f64| v.is_finite()));
        assert!(low <= point && point <= high && error >= 0.0);
        assert!(
            low <= floor && floor <= ceil && ceil <= high,
            "missed rational target"
        );
        if matches!(trial, Trial::Reweighted) {
            let old_floor: f64 = f64::from_bits(word(&old[..8])?);
            let old_ceil: f64 = f64::from_bits(word(&old[8..])?);
            assert!(
                old_floor <= old_ceil && (high < old_floor || old_ceil < low),
                "enclosure still admits stale weights"
            );
        }
    }
    // The residual endpoint must fit in i64 before adding the signed Q33
    // whole part. Even its greatest possible value cannot rescue this shift.
    assert!(
        last.row
            .corrected_phase_numerator()
            .div_euclid(1_000_000_000)
            <= -(1_i128 << 64)
    );
    assert_eq!(
        owner.project_latest(&last.row, last.closing, span).err(),
        Some(FixtureConditionedError::Enclosure(
            FixtureEnclosureError::Unrepresentable
        ))
    );
    population(owner, rows, precision);
    Ok(fields)
}

/// Inspect the numerical owner after retirement and after a refused replay.
/// # Panics
/// Require the original chart and minimum with no rows, precision or fit.
fn check_retired(history: &ConditionedHistory) {
    check_chart(history.context());
    assert!(history.configured_minimum() == 3, "changed history minimum");
    assert!(history.decision_rows().is_empty());
    assert!(history.original_rows().is_empty());
    assert!(history.current_precision_seconds().is_none());
    assert!(history.report().is_none());
}

/// Compare retirement after an accepted and a refused third append.
/// Projection expires at the first missed cutoff. Retirement waits for the last.
/// # Errors
/// Propagate a missing control observation or unexpected admission failure.
/// # Panics
/// Require inclusive publication, unchanged state on refusal and no stale refill.
#[test]
fn inclusive_and_expired() -> TestResult {
    for replay in REPLAYS {
        let rows: [Input; 3] = observations(replay)?;
        let [first, second, last]: [Input; 3] = rows;
        let late: MonotonicNs =
            MonotonicNs::new(first.through.nanoseconds().checked_add(1).ok_or("tick")?);
        assert!(late <= second.through && late <= last.through);
        let mut owner: FixtureConditionedSource = warm(&rows)?;
        let pending: PreparedFixtureConditionedAppend<'_> =
            last.prepare(&mut owner, last.terminal, CURRENT)?;
        inspect(&pending, &rows);
        pending.commit_at(first.through, CURRENT)?;
        let before: Fields = fitted(&owner, &rows, replay, Trial::Original)?;
        if last.terminal < last.closing {
            let earlier: MonotonicNs =
                MonotonicNs::new(last.closing.nanoseconds().checked_sub(1).ok_or("tick")?);
            assert_eq!(
                owner
                    .project_latest(&last.row, earlier, horizon(earlier.nanoseconds())?)
                    .err(),
                Some(FixtureConditionedError::Chronology)
            );
        }
        assert_eq!(
            owner
                .project_latest(&last.row, late, horizon(late.nanoseconds())?)
                .err(),
            Some(FixtureConditionedError::Expired)
        );
        assert!(
            committed_fields(&owner, &rows, CURRENT)?.eq(&before),
            "changed committed data"
        );

        let mut expired: FixtureConditionedSource = warm(&rows)?;
        let pending: PreparedFixtureConditionedAppend<'_> =
            last.prepare(&mut expired, last.terminal, CURRENT)?;
        inspect(&pending, &rows);
        assert_eq!(
            pending.commit_at(late, CURRENT),
            Err(FixtureConditionedError::Expired)
        );
        population(&expired, &rows[..2], PRIOR);
        assert_eq!(
            last.prepare(&mut expired, late, CURRENT).err(),
            Some(FixtureConditionedError::Expired)
        );
        population(&expired, &rows[..2], PRIOR);

        // Only the second contributor remains valid at its inclusive cutoff.
        // One tick later even a one-tick extension or leaked third row blocks restart.
        assert_eq!(
            expired.restart_after_expiry(second.through),
            Err(FixtureConditionedError::RestartUnavailable)
        );
        population(&expired, &rows[..2], PRIOR);
        let after_second: MonotonicNs =
            MonotonicNs::new(second.through.nanoseconds().checked_add(1).ok_or("tick")?);
        assert!(after_second <= last.through);
        expired.restart_after_expiry(after_second)?;
        check_retired(expired.history());

        // At that same tick only the committed third row prevents retirement.
        for at in [after_second, last.through] {
            assert!(
                matches!(
                    owner.restart_after_expiry(at),
                    Err(FixtureConditionedError::RestartUnavailable)
                ),
                "premature third retirement"
            );
            assert!(
                committed_fields(&owner, &rows, CURRENT)?.eq(&before),
                "changed fit after refused retirement"
            );
        }
        let after_third: MonotonicNs =
            MonotonicNs::new(last.through.nanoseconds().checked_add(1).ok_or("tick")?);
        owner.restart_after_expiry(after_third)?;
        check_retired(owner.history());
        assert!(
            matches!(
                last.prepare(&mut owner, after_third, CURRENT),
                Err(FixtureConditionedError::Chronology)
            ),
            "old third observation crossed restart"
        );
        check_retired(owner.history());
    }
    Ok(())
}

/// Require re-preparation on a precision change, then preserve the fit on replay.
/// # Errors
/// Propagate unexpected append failure.
/// # Panics
/// Reject premature effects, duplicate consumption and changed statistics.
#[test]
fn reconcile_and_retry() -> TestResult {
    retry_after_change(Trial::Adjacent)
}

/// Require all seven fit and projection enclosures to distinguish stale weights.
/// # Errors
/// Propagate an unexpected refusal or missing numerical observation.
/// # Panics
/// Reject a stale calculation even if the recorded precision changed correctly.
#[test]
fn reweight_and_retry() -> TestResult {
    retry_after_change(Trial::Reweighted)
}

/// Refuse the prepared third row, then recompute from the same originals.
/// # Errors
/// Propagate an unexpected preparation, publication or projection failure.
/// # Panics
/// Require rollback and one commit with the declared precision and fit.
fn retry_after_change(trial: Trial) -> TestResult {
    for replay in REPLAYS {
        let rows: [Input; 3] = observations(replay)?;
        let last: Input = rows[2];
        let changed: f64 = trial.precision();
        let mut owner: FixtureConditionedSource = warm(&rows)?;
        let pending: PreparedFixtureConditionedAppend<'_> =
            last.prepare(&mut owner, last.terminal, CURRENT)?;
        inspect(&pending, &rows);
        assert_eq!(
            pending.commit_at(last.closing, changed),
            Err(FixtureConditionedError::PrecisionChanged)
        );
        population(&owner, &rows[..2], PRIOR);
        let retry: PreparedFixtureConditionedAppend<'_> =
            last.prepare(&mut owner, last.closing, changed)?;
        inspect(&retry, &rows);
        retry.commit_at(last.closing, changed)?;
        let prior: Fields = fitted(&owner, &rows, replay, trial)?;
        assert_eq!(
            last.prepare(&mut owner, last.closing, changed).err(),
            Some(FixtureConditionedError::History(
                ConditionedHistoryError::DuplicateObservationKey
            ))
        );
        assert!(
            prior.eq(&fitted(&owner, &rows, replay, trial)?),
            "changed committed data"
        );
    }
    Ok(())
}

/// Change only the association of row three. The genuine original remains usable.
/// # Errors
/// Preserve invalid constructor and unexpected admission failures.
/// # Panics
/// Require context refusal and a single healthy third append.
#[test]
fn crossed_association() -> TestResult {
    for replay in REPLAYS {
        let rows: [Input; 3] = observations(replay)?;
        let last: Input = rows[2];
        let one: NonZeroU64 = NonZeroU64::MIN;
        let two: NonZeroU64 = NonZeroU64::new(2).ok_or("missing label")?;
        let context: DeclaredObservationContext =
            DeclaredObservationContext::new(one, one, two, one, one, one);
        let crossed: Input = Input {
            row: ExactObservationRow::new(
                context,
                last.row.observation_key(),
                last.row.reference_whole_ns(),
                last.row.reference_half(),
                last.row.corrected_phase_numerator(),
                last.row.peer_distance_seconds(),
            )?,
            ..last
        };
        last.check_phase(&crossed.row);
        let mut owner: FixtureConditionedSource = warm(&rows)?;
        assert_eq!(
            crossed.prepare(&mut owner, last.terminal, CURRENT).err(),
            Some(FixtureConditionedError::History(
                ConditionedHistoryError::ContextMismatch
            ))
        );
        population(&owner, &rows[..2], PRIOR);
        let pending: PreparedFixtureConditionedAppend<'_> =
            last.prepare(&mut owner, last.terminal, CURRENT)?;
        inspect(&pending, &rows);
        pending.commit_at(last.closing, CURRENT)?;
        fitted(&owner, &rows, replay, Trial::Original)?;
    }
    Ok(())
}
