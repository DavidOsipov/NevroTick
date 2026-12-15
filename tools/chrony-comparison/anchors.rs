// SPDX-License-Identifier: GPL-2.0-only
//! CHR-D04. Compare two raw anchors on the same fitted fixture at the same instant.
//! Delays are in units of 2^-16 second. The physical offset and rate are zero.
//! Root terms, unit weights, validity ends and skew are experimental inputs.
//! This external consumer does not select a production policy or authorize an effect.

#![forbid(unsafe_code)]

use std::{
    error::Error,
    io::{self, Write},
    num::NonZeroU64,
};
use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureAnchorProjection,
    FixtureConditionedError, FixtureConditionedSource, FixtureConditionedView, FixtureContext,
    FixtureHistory, FixtureObservation, FixtureProjectionError, FixtureProjectionTerms,
    project_fixture_anchor,
};
use time_domain::{
    MonotonicDurationNs, MonotonicNs, PhaseOffsetQ33, UtcCoordinateQ32, exchange_arithmetic,
};

/// Propagate unexpected fixture, arithmetic and output failures.
type Check<T> = Result<T, Box<dyn Error>>;
/// Seconds in a single delay unit U.
const U: f64 = 1.0 / 65_536.0;
/// Nanoseconds per second.
const SECOND: u64 = 1_000_000_000;
/// One artificial path with true forward and reverse delays in U.
#[derive(Clone, Copy)]
struct Path(u8, u8);
/// Stable symmetric link.
const S: Path = Path(4, 4);
/// Moderate asymmetric spike.
const A: Path = Path(12, 4);
/// Large symmetric delay.
const B: Path = Path(20, 20);
/// Large asymmetric delay, also used after a path change.
const C: Path = Path(36, 4);
/// Symmetric increase exactly compensating one second less aging.
const T: Path = Path(5, 5);

impl Path {
    /// Use the actual Q32 exchange owner with an instantaneous remote response.
    /// The UTC and elapsed-time coordinates share a synthetic origin. All fixture
    /// midpoints are positive multiples of 1/8 s, so conversion is exact.
    /// # Errors
    /// Reject inadmissible calendar or arithmetic input.
    /// # Panics
    /// Fail on an inexact fixture midpoint, crossed endpoints or a wrong delay.
    fn phase(self, time: MonotonicNs) -> Check<PhaseOffsetQ33> {
        assert_eq!(time.nanoseconds() % (SECOND / 8), 0);
        let middle: i128 = i128::from(time.nanoseconds() / (SECOND / 8)) << 29;
        let forward: i128 = i128::from(self.0) << 16;
        let reverse: i128 = i128::from(self.1) << 16;
        let start: i128 = middle - i128::midpoint(forward, reverse);
        let remote: UtcCoordinateQ32 = UtcCoordinateQ32::new(start + forward)?;
        let fact: time_domain::ExchangeArithmetic = exchange_arithmetic(
            UtcCoordinateQ32::new(start)?,
            remote,
            remote,
            UtcCoordinateQ32::new(start + forward + reverse)?,
        )?;
        assert_eq!(fact.offset().numerator(), forward - reverse);
        assert_eq!(fact.round_trip().numerator(), forward + reverse);
        Ok(fact.offset())
    }

    /// Supply one root dispersion unit and one further unit per elapsed second.
    /// # Errors
    /// Preserve mandatory term admission.
    fn terms(self) -> Result<FixtureProjectionTerms, FixtureProjectionError> {
        FixtureProjectionTerms::new((f64::from(self.0) + f64::from(self.1)) * U / 2.0, U, U)
    }
}

/// Apply one scenario on a declared chart. Different generations cannot be mixed.
fn context(generation: NonZeroU64) -> FixtureContext {
    FixtureContext::new(NonZeroU64::MIN, NonZeroU64::MIN, generation)
}

/// Project each held observation with its own terms and the current fit.
/// Equal distance keeps the earlier observation. Scanning at most 64 rows
/// exercises both choices without fitting twice or changing sample order.
/// # Errors
/// Preserve unavailable time, index and projection errors.
/// # Panics
/// Reject a missing sidecar or inconsistent anchor, rate or report time.
fn choices(
    history: &FixtureHistory,
    paths: &[Path],
    at: MonotonicNs,
) -> Check<(usize, FixtureAnchorProjection, FixtureAnchorProjection)> {
    assert_eq!(history.sample_count(), paths.len());
    let latest: MonotonicNs = history.reference().ok_or("no latest")?;
    let project = |index: usize| -> Check<FixtureAnchorProjection> {
        let stamp: MonotonicNs = history
            .observation(index)
            .ok_or("missing observation")?
            .observed_at();
        let path: Path = *paths.get(index).ok_or("missing path")?;
        let value: FixtureAnchorProjection =
            project_fixture_anchor(history, history.context(), index, stamp, at, path.terms()?)?;
        assert_eq!(value.anchor_observed_at(), stamp);
        assert_eq!(value.latest_observed_at(), latest);
        assert_eq!(value.fit_reference(), latest);
        assert_eq!(value.projected_at(), at);
        assert_eq!(value.anchor_elapsed(), at.duration_since(stamp)?);
        Ok(value)
    };
    let mut best: usize = 0;
    let mut distance: f64 = project(0)?.distance_seconds();
    for index in 1..paths.len() {
        let candidate: f64 = project(index)?.distance_seconds();
        if candidate < distance {
            best = index;
            distance = candidate;
        }
    }
    let tight: FixtureAnchorProjection = project(best)?;
    let newest: FixtureAnchorProjection = project(paths.len() - 1)?;
    assert_eq!(
        newest.phase_rate_seconds_per_second().to_bits(),
        tight.phase_rate_seconds_per_second().to_bits()
    );
    Ok((best, newest, tight))
}

/// Compare the conditioned raw projection at the inclusive cutoff with the
/// fixed unit-weight projection. A small outward enclosure is permitted.
/// # Errors
/// Preserve setup and checked numerical failures.
/// # Panics
/// Fail if the rate changes, raw interval is displaced or an expired input survives.
fn conditioned(
    source: &FixtureConditionedSource,
    raw: &FixtureAnchorProjection,
    correction_sixths: i32,
    at: MonotonicNs,
) -> Check<()> {
    let latest: &ExactObservationRow = source.history().newest_row().ok_or("no newest")?;
    let horizon: MonotonicDurationNs = at.duration_since(MonotonicNs::new(0))?;
    let view: FixtureConditionedView<'_> = source.project_latest(latest, at, horizon)?;
    assert_eq!(view.contributors().len(), 3);
    assert_eq!(
        view.fit().report().frequency_ratio().value().to_bits(),
        raw.phase_rate_seconds_per_second().to_bits()
    );
    let expected: f64 = f64::from(correction_sixths) * U / 6.0;
    let correction: time_core::ConditionedPhaseSeconds = view.fit().phase_correction_seconds();
    assert!(correction.lower() <= expected && expected <= correction.upper());
    let scale: f64 = 8_589_934_592.0;
    let low: f64 = (raw.center_seconds() - raw.distance_seconds()) * scale;
    let high: f64 = (raw.center_seconds() + raw.distance_seconds()) * scale;
    let outer_low: f64 = f64::from(i32::try_from(view.interval().lower())?);
    let outer_high: f64 = f64::from(i32::try_from(view.interval().upper())?);
    assert!((0.0..=1.0).contains(&(low - outer_low)));
    assert!((0.0..=1.0).contains(&(outer_high - high)));
    let late: MonotonicNs = MonotonicNs::new(at.nanoseconds().checked_add(1).ok_or("late")?);
    assert!(matches!(
        source.project_latest(latest, late, horizon),
        Err(FixtureConditionedError::Expired)
    ));
    Ok(())
}

/// Replay one trace through the two history owners with an identical final rate.
/// # Errors
/// Propagate admission and output failures.
/// # Panics
/// Fail if a foreign chart is usable or either selector changes its decision.
fn replay(
    name: &str,
    paths: [Path; 3],
    expected: usize,
    generation: NonZeroU64,
    out: &mut impl Write,
) -> Check<()> {
    let chart: FixtureContext = context(generation);
    let one: NonZeroU64 = NonZeroU64::MIN;
    let declared: DeclaredObservationContext =
        DeclaredObservationContext::new(one, one, generation, one, generation, one);
    let mut fixed: FixtureHistory = FixtureHistory::new(chart);
    let mut source: FixtureConditionedSource = FixtureConditionedSource::new(declared, 3)?;
    let start: u64 = if generation == one {
        SECOND
    } else {
        4 * SECOND
    };
    let at: MonotonicNs = MonotonicNs::new(start + 2 * SECOND + SECOND / 4);
    for (index, path) in paths.iter().copied().enumerate() {
        let ordinal: u64 = u64::try_from(index)?;
        let key: NonZeroU64 = NonZeroU64::new(ordinal + 1).ok_or("zero")?;
        let time: MonotonicNs = MonotonicNs::new(start + ordinal * SECOND);
        let offset: PhaseOffsetQ33 = path.phase(time)?;
        fixed.try_append(FixtureObservation::new(chart, time, offset, 1.0)?)?;
        let row: ExactObservationRow = ExactObservationRow::new(
            declared,
            key,
            time.nanoseconds(),
            false,
            offset
                .numerator()
                .checked_mul(i128::from(SECOND))
                .ok_or("phase")?,
            U,
        )?;
        let received: MonotonicNs = MonotonicNs::new(time.nanoseconds() + 1_000_000);
        let through: MonotonicNs = if index == 0 {
            at
        } else {
            MonotonicNs::new(at.nanoseconds() + SECOND)
        };
        source.append(row, U, received, through, received, path.terms()?)?;
    }
    let foreign: NonZeroU64 = if generation == one {
        NonZeroU64::new(2).ok_or("zero")?
    } else {
        one
    };
    assert!(matches!(
        project_fixture_anchor(
            &fixed,
            context(foreign),
            0,
            MonotonicNs::new(start),
            at,
            paths[0].terms()?
        ),
        Err(FixtureProjectionError::ContextMismatch)
    ));
    let (best, newest, tight): (usize, FixtureAnchorProjection, FixtureAnchorProjection) =
        choices(&fixed, &paths, at)?;
    assert_eq!(best, expected, "wrong anchor in {name}");
    let sixths: i32 = match name {
        "SSA" => -1,
        "SSC" => -4,
        "SCC" => 28,
        "SSS" | "SSB" | "SST" | "CCC" => 0,
        _ => return Err("unlisted trace".into()),
    };
    conditioned(&source, &newest, sixths, at)?;
    write!(out, "{name} {best}")?;
    for value in [
        newest.phase_rate_seconds_per_second(),
        newest.center_seconds(),
        newest.distance_seconds(),
        tight.center_seconds(),
        tight.distance_seconds(),
    ] {
        write!(out, " {}", 4.0 * value / U)?;
    }
    writeln!(out)?;
    Ok(())
}

/// An evicted cheap observation may never name its replacement at the same index.
/// # Errors
/// Preserve construction, projection or state-transition failures.
/// # Panics
/// Require the selected anchor to change and the earlier timestamp to fail.
fn eviction() -> Check<()> {
    let chart: FixtureContext = context(NonZeroU64::MIN);
    let mut fixed: FixtureHistory = FixtureHistory::new(chart);
    let at: MonotonicNs = MonotonicNs::new(9 * SECOND);
    let mut paths: [Path; 64] = [B; 64];
    paths[0] = S;
    for (index, path) in paths.iter().copied().enumerate() {
        let time: MonotonicNs = MonotonicNs::new(SECOND + u64::try_from(index)? * (SECOND / 8));
        fixed.try_append(FixtureObservation::new(
            chart,
            time,
            path.phase(time)?,
            1.0,
        )?)?;
    }
    let (best, _, before): (usize, FixtureAnchorProjection, FixtureAnchorProjection) =
        choices(&fixed, &paths, at)?;
    assert_eq!(best, 0);
    assert_eq!(before.distance_seconds().to_bits(), (13.0 * U).to_bits());
    fixed.try_append(FixtureObservation::new(chart, at, B.phase(at)?, 1.0)?)?;
    assert!(matches!(
        project_fixture_anchor(
            &fixed,
            chart,
            0,
            before.anchor_observed_at(),
            at,
            S.terms()?
        ),
        Err(FixtureProjectionError::AnchorMismatch)
    ));
    let (after, _, new): (usize, FixtureAnchorProjection, FixtureAnchorProjection) =
        choices(&fixed, &[B; 64], at)?;
    assert_eq!(after, 63);
    assert_eq!(new.distance_seconds().to_bits(), (21.0 * U).to_bits());
    Ok(())
}

/// Emit the two choices in quarter U for independent exact comparison.
/// # Errors
/// Fail on any unfulfilled numerical precondition or undelivered row.
fn main() -> Check<()> {
    let mut out: io::StdoutLock<'_> = io::stdout().lock();
    for (name, paths, index) in [
        ("SSS", [S, S, S], 2),
        ("SSA", [S, S, A], 1),
        ("SSB", [S, S, B], 1),
        ("SSC", [S, S, C], 1),
        ("SCC", [S, C, C], 0),
        ("SST", [S, S, T], 1),
    ] {
        replay(name, paths, index, NonZeroU64::MIN, &mut out)?;
    }
    replay(
        "CCC",
        [C, C, C],
        2,
        NonZeroU64::new(2).ok_or("zero")?,
        &mut out,
    )?;
    eviction()?;
    out.flush()?;
    Ok(())
}
