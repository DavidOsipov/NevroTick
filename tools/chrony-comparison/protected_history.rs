// SPDX-License-Identifier: GPL-2.0-only
//! Private Core integration experiment. Use only the three records from one
//! independently checked controlled Engine pair. No live clock or trust claim.
//! Exact phases, binaries and test output remain in private experiment custody.

#![forbid(unsafe_code)]

use std::{io::Read, num::NonZeroU64};
use time_core::{
    ConditionedHistory, ConditionedHistoryError, DeclaredObservationContext, ExactObservationRow,
    FixtureConditionedError, FixtureConditionedSource, FixtureProjectionTerms,
    PreparedFixtureConditionedAppend,
};
use time_domain::MonotonicNs;

use super::TestResult;

/// The independent reader must admit the original digest and extent before compilation.
const INPUT: &[u8; 384] = include_bytes!("protected.observations");
/// Synthetic current precision in seconds. The original historical quantum was 2^-10.
const CURRENT: f64 = 1.0 / 2_048.0;
/// Different committed precision makes partial publication visible.
const PRIOR: f64 = 1.0 / 4_096.0;

/// One historical receipt with an experimental clock map and lifetime.
#[derive(Clone, Copy)]
struct Input {
    /// Original measured row, with no synthetic phase correction.
    row: ExactObservationRow,
    /// Trailing receive, irrespective of later worker processing.
    received: MonotonicNs,
    /// Last guarded processing of the paired reports.
    joined: MonotonicNs,
    /// Inclusive lifetime on the one shared test chart.
    through: MonotonicNs,
    /// Full root terms for projection, independent of the peer weight.
    terms: FixtureProjectionTerms,
}

/// Read one fixed field without accepting an incomplete prefix.
/// # Errors
/// Propagate the first short read.
fn take<const N: usize>(input: &mut &[u8]) -> std::io::Result<[u8; N]> {
    let mut bytes: [u8; N] = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

impl Input {
    /// Preserve keys, exact midpoint and phase. Only the association label changes.
    /// # Errors
    /// Reject unavailable fields, exhausted time arithmetic and failed constructors.
    /// # Panics
    /// Detect a substituted receipt, context, timestamp, distance or record extent.
    fn read(mut input: &[u8], expected: (u64, u64), lifetime: Option<u64>) -> TestResult<Self> {
        let key: NonZeroU64 =
            NonZeroU64::new(u64::from_le_bytes(take(&mut input)?)).ok_or("missing key")?;
        let association: NonZeroU64 =
            NonZeroU64::new(u64::from_le_bytes(take(&mut input)?)).ok_or("missing association")?;
        assert_eq!((key.get(), association.get()), expected);
        let start: u64 = u64::from_le_bytes(take(&mut input)?);
        let lead: u64 = u64::from_le_bytes(take(&mut input)?);
        let midpoint: u64 = u64::from_le_bytes(take(&mut input)?);
        let receive: u64 = u64::from_le_bytes(take(&mut input)?);
        let age: u64 = u64::from_le_bytes(take(&mut input)?);
        let joined: u64 = u64::from_le_bytes(take(&mut input)?);
        let phase: i128 = i128::from_le_bytes(take(&mut input)?);
        let peer: f64 = f64::from_le_bytes(take(&mut input)?);
        let delay: f64 = f64::from_le_bytes(take(&mut input)?);
        let dispersion: f64 = f64::from_le_bytes(take(&mut input)?);
        let root_delay: f64 = f64::from_le_bytes(take(&mut input)?);
        let root_dispersion: f64 = f64::from_le_bytes(take(&mut input)?);
        let root: f64 = f64::from_le_bytes(take(&mut input)?);
        assert_eq!(input, []);
        assert!(start < lead && lead <= receive);
        assert_eq!(start.checked_add(lead), Some(midpoint));
        assert_eq!(joined.checked_sub(receive), Some(age));
        assert_eq!(peer.to_bits(), (delay / 2.0 + dispersion).to_bits());
        assert_eq!(
            root.to_bits(),
            (root_delay / 2.0 + root_dispersion).to_bits()
        );
        assert!(peer < root);
        let one: NonZeroU64 = NonZeroU64::MIN;
        let context: DeclaredObservationContext =
            DeclaredObservationContext::new(one, one, association, one, one, one);
        // Leave exactly 100 ns after the join on the first row. Every row gets
        // the same duration from its own receive, never from processing time.
        let span: u64 = match lifetime {
            Some(original) => original,
            None => age.checked_add(100).ok_or("lifetime")?,
        };
        Ok(Self {
            row: ExactObservationRow::new(
                context,
                key,
                midpoint / 2,
                midpoint % 2 == 1,
                phase,
                peer,
            )?,
            received: MonotonicNs::new(receive),
            joined: MonotonicNs::new(joined),
            through: MonotonicNs::new(receive.checked_add(span).ok_or("expiry")?),
            terms: FixtureProjectionTerms::new(root_delay / 2.0, root_dispersion, 1.0 / 64.0)?,
        })
    }

    /// Prepare at a supplied monotonic tick without changing receipt or expiry.
    /// # Errors
    /// Preserve the original refusal with the committed owner untouched.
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

    /// Begin a new warmup with this exact observation.
    /// # Errors
    /// Propagate any initial history or lifetime refusal.
    fn begin(&self) -> TestResult<FixtureConditionedSource> {
        let mut owner: FixtureConditionedSource =
            FixtureConditionedSource::new(self.row.context(), 3)?;
        owner.append(
            self.row,
            PRIOR,
            self.received,
            self.through,
            self.joined,
            self.terms,
        )?;
        Ok(owner)
    }
}

/// Preserve one pair's chronological order across the two independent owners.
/// # Errors
/// Reject an invalid trace or an unrepresentable span.
/// # Panics
/// Fail on detached processing coordinates or missing age discrimination.
fn observations() -> TestResult<[Input; 3]> {
    let first: Input = Input::read(&INPUT[..128], (1, 1), None)?;
    let span: u64 = first.through.duration_since(first.received)?.nanoseconds();
    let second: Input = Input::read(&INPUT[128..256], (2, 1), Some(span))?;
    let last: Input = Input::read(&INPUT[256..], (4, 2), Some(span))?;
    assert_eq!(first.joined, second.joined);
    assert_eq!(first.joined, last.joined);
    assert!(first.received < second.received && second.received < last.received);
    assert_eq!(
        first.through.duration_since(last.joined)?.nanoseconds(),
        100
    );
    Ok([first, second, last])
}

/// Compare the exact projection of all supplied rows, including the half bit.
/// # Panics
/// Fail on missing, extra, reordered, reweighted or relabeled observations.
fn assert_rows(rows: &[ExactObservationRow], expected: &[Input]) {
    assert_eq!(rows.len(), expected.len());
    for (actual, original) in rows.iter().zip(expected) {
        assert_eq!(actual.observation_key(), original.row.observation_key());
        assert_eq!(actual.context(), original.row.context());
        assert_eq!(
            actual.reference_whole_ns(),
            original.row.reference_whole_ns()
        );
        assert_eq!(actual.reference_half(), original.row.reference_half());
        // Report only ordering on failure. The values can reveal a date.
        assert_eq!(
            actual
                .corrected_phase_numerator()
                .cmp(&original.row.corrected_phase_numerator()),
            std::cmp::Ordering::Equal
        );
        assert_eq!(
            actual.peer_distance_seconds().to_bits(),
            original.row.peer_distance_seconds().to_bits()
        );
    }
}

/// Check the complete warmup before and after the consuming operation.
/// # Panics
/// Refuse any premature fit, owner change or partial numerical publication.
fn warm(owner: &FixtureConditionedSource, expected: &[Input], precision: f64) {
    let history: &ConditionedHistory = owner.history();
    assert_eq!(history.context(), expected[0].row.context());
    assert_eq!(history.configured_minimum(), 3);
    assert!(history.report().is_none());
    assert_eq!(history.sample_count(), expected.len());
    assert_eq!(history.retained_prefix(), 0);
    assert_eq!(
        history.current_precision_seconds().map(f64::to_bits),
        Some(precision.to_bits())
    );
    assert_rows(history.decision_rows(), expected);
    assert_rows(history.original_rows(), expected);
}

/// Verify the two original contributors before any final check.
/// # Panics
/// Refuse an altered lifetime, timing operand, key or root contribution.
fn staged(pending: &PreparedFixtureConditionedAppend<'_>, rows: &[Input]) {
    assert_rows(pending.input_rows(), rows);
    assert_eq!(pending.contributors().len(), rows.len());
    for (stamp, original) in pending.contributors().iter().zip(rows) {
        assert_eq!(stamp.key(), original.row.observation_key());
        assert_eq!(stamp.received_at(), original.received);
        assert_eq!(stamp.valid_through(), original.through);
        assert_eq!(
            stamp.half_delay_seconds().to_bits(),
            original.terms.half_delay_seconds().to_bits()
        );
    }
}

/// Check the older contributor on two separate timelines without any rewind.
/// # Errors
/// Propagate unexpected preparation, arithmetic and publication failures.
/// # Panics
/// Require inclusion at the exact cutoff and refusal one nanosecond later.
#[test]
fn original_receive_cutoff() -> TestResult {
    let rows: [Input; 3] = observations()?;
    let [first, second, _]: [Input; 3] = rows;
    let after: MonotonicNs = MonotonicNs::new(
        first
            .through
            .nanoseconds()
            .checked_add(1)
            .ok_or("next tick")?,
    );
    assert!(after <= second.through);
    for at in [first.through, after] {
        let mut owner: FixtureConditionedSource = first.begin()?;
        warm(&owner, &rows[..1], PRIOR);
        let pending: PreparedFixtureConditionedAppend<'_> =
            second.prepare(&mut owner, second.joined, CURRENT)?;
        staged(&pending, &rows[..2]);
        let outcome: Result<(), FixtureConditionedError> = pending.commit_at(at, CURRENT);
        if at == after {
            assert_eq!(outcome, Err(FixtureConditionedError::Expired));
            warm(&owner, &rows[..1], PRIOR);
            assert!(matches!(
                second.prepare(&mut owner, after, CURRENT),
                Err(FixtureConditionedError::Expired)
            ));
            warm(&owner, &rows[..1], PRIOR);
        } else {
            outcome?;
            warm(&owner, &rows[..2], CURRENT);
        }
    }
    Ok(())
}

/// Reprepare at the changed precision and consume once before the cutoff.
/// # Errors
/// Propagate unexpected preparation or publication failure.
/// # Panics
/// Reject a single-bit precision change, then require exactly one new row.
#[test]
fn precision_reconciliation() -> TestResult {
    let rows: [Input; 3] = observations()?;
    let [first, second, _]: [Input; 3] = rows;
    let mut owner: FixtureConditionedSource = first.begin()?;
    let changed: f64 = CURRENT.next_up();
    let pending: PreparedFixtureConditionedAppend<'_> =
        second.prepare(&mut owner, second.joined, CURRENT)?;
    staged(&pending, &rows[..2]);
    assert_eq!(
        pending.commit_at(second.joined, changed),
        Err(FixtureConditionedError::PrecisionChanged)
    );
    warm(&owner, &rows[..1], PRIOR);
    let retry: PreparedFixtureConditionedAppend<'_> =
        second.prepare(&mut owner, second.joined, changed)?;
    staged(&retry, &rows[..2]);
    retry.commit_at(first.through, changed)?;
    warm(&owner, &rows[..2], changed);
    assert!(matches!(
        second.prepare(&mut owner, first.through, changed),
        Err(FixtureConditionedError::History(
            ConditionedHistoryError::DuplicateObservationKey
        ))
    ));
    warm(&owner, &rows[..2], changed);
    Ok(())
}

/// The later successful calculation belongs to another original KE association.
/// # Errors
/// Propagate failed independent warmup or publication.
/// # Panics
/// Reject a mixed history and admit the intact receipt on its own fresh owner.
#[test]
fn distinct_exchange_owners() -> TestResult {
    let rows: [Input; 3] = observations()?;
    let [first, second, last]: [Input; 3] = rows;
    let mut owner: FixtureConditionedSource = first.begin()?;
    second
        .prepare(&mut owner, second.joined, CURRENT)?
        .commit_at(second.joined, CURRENT)?;
    warm(&owner, &rows[..2], CURRENT);
    assert!(matches!(
        last.prepare(&mut owner, last.joined, CURRENT),
        Err(FixtureConditionedError::History(
            ConditionedHistoryError::ContextMismatch
        ))
    ));
    warm(&owner, &rows[..2], CURRENT);
    let separate: FixtureConditionedSource = last.begin()?;
    warm(&separate, &rows[2..], PRIOR);
    warm(&owner, &rows[..2], CURRENT);
    Ok(())
}
