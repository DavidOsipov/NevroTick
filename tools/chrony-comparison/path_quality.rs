// SPDX-License-Identifier: GPL-2.0-only
//! CHR-D07. Include only as a child of Engine quality tests in a disposable copy.
//! Coordinates are synthetic. One unit of path time is 1/64 second.
//! The path labels and true offset belong to the experiment, never to Engine.

use super::{
    ConditionalQuality, DeclaredQualityAssumptions, FixtureTiming, QualityRefusal, RunClockContext,
    TransportFacts, assumptions, evaluate_conditional_quality, exact, facts_in_run,
};
use crate::{ExperimentalReferenceNs, RelativeMeasurementRefusal};
use std::{
    error::Error,
    fs::File,
    io::Write,
    ptr,
    sync::Arc,
    time::{Duration, Instant},
};

/// Preserve checked fixture and I/O failures.
type Check<T> = Result<T, Box<dyn Error>>;

/// Construct measured facts with the original header helper. It fixes T2−T1 at 16 units.
/// # Errors
/// Preserve setup, measurement and representation refusals.
/// # Panics
/// Reject an impossible physical interpretation or an incorrect phase or age.
fn capture(
    run: &Arc<RunClockContext>,
    start: u32,
    [forward, back, lead]: [u16; 3],
    age: u64,
) -> Check<TransportFacts> {
    assert_eq!(u32::from(forward) + u32::from(lead), 16);
    let elapsed: u64 = (u64::from(forward) + 1 + u64::from(back)) * 15_625_000;
    let facts: TransportFacts = facts_in_run(
        FixtureTiming {
            run: Arc::clone(run),
            start_seconds: start,
            processing_ms: age,
        },
        elapsed,
        i64::try_from(elapsed)?,
        0,
        1 << 26,
        -10,
        [0, 128],
    )?;
    let twice_estimate: i128 = 2 * i128::from(lead) + i128::from(forward) - i128::from(back);
    assert_eq!(
        facts.measurement()?.nominal_phase().numerator(),
        twice_estimate * (1 << 26) * 1_000_000_000
    );
    assert_eq!(
        facts.measurement()?.acquisition_age(),
        Duration::from_millis(age)
    );
    Ok(facts)
}

/// Write one checked 96-byte record. Keep the age, both readings and both distances distinct.
/// # Errors
/// Preserve conversion, quality, midpoint and output failures.
/// # Panics
/// A changed owner or an unexpected half nanosecond fails this exact fixture.
fn export(
    output: &mut Vec<u8>,
    group: u64,
    second: u32,
    first: &TransportFacts,
    facts: &TransportFacts,
    declared: &DeclaredQualityAssumptions,
) -> Check<()> {
    let result: ConditionalQuality<'_> = evaluate_conditional_quality(facts, declared)?;
    assert!(ptr::eq(result.original_facts(), facts));
    assert!(ptr::eq(result.declared_assumptions(), declared));
    let reference: ExperimentalReferenceNs =
        result.original_facts().relative_to(first)?.row_reference();
    assert!(!reference.has_half_nanosecond());
    for value in [group, u64::from(second) + 1, reference.whole_nanoseconds()] {
        output.extend(value.to_le_bytes());
    }
    output.extend(result.nominal_phase().numerator().to_le_bytes());
    for instant in [facts.read_return().mono_after, facts.processing()] {
        let elapsed: Duration = instant
            .checked_duration_since(facts.run_context.origin)
            .ok_or("before origin")?;
        output.extend(u64::try_from(elapsed.as_nanos())?.to_le_bytes());
    }
    output.extend(u64::try_from(result.acquisition_age().as_nanos())?.to_le_bytes());
    for seconds in [
        result.peer_distance_seconds(),
        result.adjusted_delay_seconds(),
        result.peer_dispersion_seconds(),
        result.root_distance_seconds(),
    ] {
        output.extend(seconds.to_le_bytes());
    }
    Ok(())
}

/// Distinguish path delay from real offset with identical endpoint readings.
/// # Errors
/// Preserve capture, measurement and conditional evaluation failures.
/// # Panics
/// Fail if indistinguishable histories diverge or if the exact limit changes.
#[test]
fn physical_paths() -> Check<()> {
    let run: Arc<RunClockContext> = Arc::new(RunClockContext {
        origin: Instant::now(),
    });
    let declared: DeclaredQualityAssumptions = assumptions([1.0, 40.0 / 64.0, 1.0])?;
    for (left, right) in [([16, 16, 0], [12, 20, 4]), ([16, 8, 0], [12, 12, 4])] {
        let first: TransportFacts = capture(&run, 0, left, 7)?;
        let other: TransportFacts = capture(&run, 0, right, 7)?;
        assert_eq!(first.peer_receive_bits(), other.peer_receive_bits());
        assert_eq!(first.peer_transmit_bits(), other.peer_transmit_bits());
        let mut a: Vec<u8> = Vec::new();
        let mut b: Vec<u8> = Vec::new();
        export(&mut a, 1, 0, &first, &first, &declared)?;
        export(&mut b, 1, 0, &first, &other, &declared)?;
        assert_eq!(a, b);
    }
    let negative: TransportFacts = capture(&run, 0, [16, 24, 0], 7)?;
    let exact_limit: f64 = 2503.0 / 4096.0;
    exact(
        evaluate_conditional_quality(&negative, &declared)?.delay_minus_dispersion_seconds(),
        exact_limit,
    );
    let at: DeclaredQualityAssumptions = assumptions([1.0, exact_limit, 1.0])?;
    let below: DeclaredQualityAssumptions = assumptions([1.0, exact_limit.next_down(), 1.0])?;
    exact(
        evaluate_conditional_quality(&negative, &at)?.peer_distance_seconds(),
        1337.0 / 4096.0,
    );
    assert!(matches!(
        evaluate_conditional_quality(&negative, &below),
        Err(QualityRefusal::AdjustedDelay)
    ));
    for age in [7, 127] {
        let late: TransportFacts = capture(&run, 0, [16, 25, 0], age)?;
        assert!(matches!(
            evaluate_conditional_quality(&late, &declared),
            Err(QualityRefusal::AdjustedDelay)
        ));
    }
    let foreign: Arc<RunClockContext> = Arc::new(RunClockContext { origin: run.origin });
    let second: TransportFacts = capture(&foreign, 0, [16, 24, 0], 7)?;
    assert!(matches!(
        second.relative_to(&negative),
        Err(RelativeMeasurementRefusal::DifferentRun)
    ));
    Ok(())
}

/// Publish only the bounded healthy rows and a separate slow-processing branch.
/// # Errors
/// Preserve any failed measurement, quality decision, conversion or output operation.
/// # Panics
/// An accepted spike or changed transfer extent fails before file creation.
#[test]
fn path_trace() -> Check<()> {
    let run: Arc<RunClockContext> = Arc::new(RunClockContext {
        origin: Instant::now(),
    });
    let declared: DeclaredQualityAssumptions = assumptions([1.0, 40.0 / 64.0, 1.0])?;
    let mut rows: Vec<u8> = Vec::with_capacity(23 * 96);
    let first: TransportFacts = capture(&run, 0, [16, 16, 0], 7)?;
    export(&mut rows, 1, 0, &first, &first, &declared)?;
    for (second, age) in [(1, 11), (2, 13), (3, 7), (4, 7)] {
        let back: u16 = if second == 3 { 32 } else { 16 };
        let facts: TransportFacts = capture(&run, second, [16, back, 0], age)?;
        if second == 3 {
            assert!(matches!(
                evaluate_conditional_quality(&facts, &declared),
                Err(QualityRefusal::AdjustedDelay)
            ));
        } else {
            export(&mut rows, 1, second, &first, &facts, &declared)?;
        }
    }
    for group in 1..=3 {
        for (second, age) in [(5, 7), (6, 11), (7, 13)] {
            let facts: TransportFacts = capture(&run, second, [16, 8, 0], age)?;
            export(&mut rows, group, second, &first, &facts, &declared)?;
        }
    }
    let delayed: TransportFacts = capture(&run, 7, [16, 8, 0], 127)?;
    export(&mut rows, 1, 7, &first, &delayed, &declared)?;
    assert_eq!(rows.len(), 14 * 96);
    // Same hard limit, longer return path, one lost sampling slot. Emit
    // only the real quality consumer's accepted results in original order.
    for group in 1..=3 {
        for (second, age) in [(5, 7), (6, 7), (7, 11), (8, 13)] {
            let back: u16 = if second == 6 { 25 } else { 24 };
            let facts: TransportFacts = capture(&run, second, [16, back, 0], age)?;
            if second == 6 {
                assert!(matches!(
                    evaluate_conditional_quality(&facts, &declared),
                    Err(QualityRefusal::AdjustedDelay)
                ));
            } else {
                export(&mut rows, group, second, &first, &facts, &declared)?;
            }
        }
    }
    assert_eq!(rows.len(), 23 * 96);
    File::create_new("observations")?.write_all(&rows)?;
    Ok(())
}

/// Keep the run and endpoint unchanged before and after a gap in usable samples.
/// # Errors
/// Preserve capture, absolute quality, identity, representation and I/O failures.
/// # Panics
/// Require both spikes above the absolute limit to be refused before export.
#[test]
fn unchanged_path() -> Check<()> {
    let run: Arc<RunClockContext> = Arc::new(RunClockContext {
        origin: Instant::now(),
    });
    let declared: DeclaredQualityAssumptions = assumptions([1.0, 40.0 / 64.0, 1.0])?;
    let first: TransportFacts = capture(&run, 0, [16, 16, 0], 7)?;
    let mut rows: Vec<u8> = Vec::with_capacity(13 * 96);
    export(&mut rows, 1, 0, &first, &first, &declared)?;
    for second in (1..=10).chain(16..=19) {
        let back: u16 = match second {
            1..=5 | 7 => 16,
            9 | 17 => 25,
            _ => 24,
        };
        let age: u64 = match second {
            18 => 11,
            19 => 13,
            _ => 7,
        };
        let facts: TransportFacts = capture(&run, second, [16, back, 0], age)?;
        if matches!(second, 9 | 17) {
            assert!(matches!(
                evaluate_conditional_quality(&facts, &declared),
                Err(QualityRefusal::AdjustedDelay)
            ));
        } else {
            export(&mut rows, 1, second, &first, &facts, &declared)?;
        }
    }
    assert_eq!(rows.len(), 13 * 96);
    File::create_new("delay-observations")?.write_all(&rows)?;
    Ok(())
}
