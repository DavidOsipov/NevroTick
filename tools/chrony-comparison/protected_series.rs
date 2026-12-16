// SPDX-License-Identifier: GPL-2.0-only
//! Observe one C91 series in an isolated Linux worker test copy.
//! Only published numerical rows can reach the exporter. Files and diagnostics
//! remain private because even a phase difference can disclose the local date.

#![forbid(unsafe_code)]

use std::{
    fs::File,
    io::Write,
    ptr,
    time::{Duration, Instant},
};

use super::{ConditionalQuality, Failure, ReceiptTiming, numerics_tests};
use crate::nts_ke_experiment::managed_preview::SeriesMeasurement;
use crate::{ExperimentalReferenceNs, ManagedProtectedReceipt};

/// No transferable receipt, authority, address or absolute wall field.
pub(super) struct Row {
    /// Association comparison only. The published row supplies the serial.
    same_association: bool,
    /// Acceptance, commit and processing observations and measured ages in ns.
    ticks: [u64; 8],
    /// The same invocation origin used for the publication footer.
    origin: Instant,
    /// Signed local difference before any floating-point conversion.
    wall_ns: i64,
    /// Clock intervals, precision, adjusted delay and dispersion.
    peer: [f64; 5],
    /// Root delay and dispersion. Both distances come from publication.
    root: [f64; 2],
}

/// Narrow only a duration representable in this private trace.
/// # Errors
/// Reject an exhausted unsigned coordinate.
fn nanos(span: Duration) -> Result<u64, Failure> {
    u64::try_from(span.as_nanos()).map_err(|_| Failure::Control)
}

/// Capture one successful calculation while its original receipt is borrowed.
/// # Errors
/// Reject missing, reversed, inconsistent or unrepresentable coordinates.
/// # Panics
/// Reject a detached receipt, chart, exchange or age before storing any series.
pub(super) fn capture(
    receipts: &[ManagedProtectedReceipt; 3],
    index: usize,
    value: &ConditionalQuality<'_, ManagedProtectedReceipt>,
    timing: &ReceiptTiming,
    individual: Instant,
    closing: Instant,
    elapsed: Duration,
) -> Result<Row, Failure> {
    let receipt: &ManagedProtectedReceipt = receipts.get(index).ok_or(Failure::Control)?;
    assert!(ptr::eq(value.original_receipt(), receipt));
    assert!(receipt.same_invocation(&receipts[0]));
    assert!(
        receipts[..index]
            .iter()
            .all(|prior: &ManagedProtectedReceipt| !receipt.same_exchange(prior))
    );
    let tick = |at: Instant| -> Result<u64, Failure> {
        nanos(
            at.checked_duration_since(timing.run_context.origin)
                .ok_or(Failure::Deadline)?,
        )
    };
    let acquisition: Duration = value.acquisition_age();
    let common: Duration = acquisition.checked_add(elapsed).ok_or(Failure::Deadline)?;
    assert_eq!(
        receipt.received_at().checked_add(common),
        Some(closing),
        "joint receive age"
    );
    let own: Duration = value.age_at_join().ok_or(Failure::Deadline)?;
    assert_eq!(receipt.received_at().checked_add(own), Some(individual));
    let ticks: [u64; 8] = [
        tick(timing.accepted_at)?,
        tick(timing.committed_at)?,
        tick(individual)?,
        tick(closing)?,
        nanos(acquisition)?,
        nanos(own)?,
        nanos(elapsed)?,
        nanos(common)?,
    ];
    let start: i128 = numerics_tests::ntp_nanoseconds(timing.captures[0].1)?;
    let finish: i128 = numerics_tests::ntp_nanoseconds(timing.captures[2].1)?;
    let wall_ns: i64 = i64::try_from(finish.checked_sub(start).ok_or(Failure::Control)?)
        .map_err(|_| Failure::Control)?;
    Ok(Row {
        same_association: receipt.same_ke_association(&receipts[0]),
        ticks,
        origin: timing.run_context.origin,
        wall_ns,
        peer: [
            value.local_interval().seconds(),
            value.raw_round_trip().seconds(),
            value.combined_precision_seconds(),
            value.adjusted_delay_seconds(),
            value.peer_dispersion_seconds(),
        ],
        root: [value.root_delay_seconds(), value.root_dispersion_seconds()],
    })
}

/// Write one 3 × 208-byte series and its six-word publication footer.
/// Take the serial, acquisition coordinates, exact reference, phase and
/// both distances solely from publication. Narrow the exact reference to
/// the private record's half-nanosecond field only here, outside all gates.
/// # Errors
/// Preserve invalid coordinates, creation, write or flush failures. Only
/// a successful test and independently admitted bytes permit consumption.
/// # Panics
/// Reject a row from another invocation chart.
pub(super) fn export(
    rows: [(SeriesMeasurement, Row); 3],
    at: Instant,
    remaining: [Duration; 3],
    deadline: Instant,
    mapping_end: Instant,
    acceptance: bool,
) -> Result<(), Failure> {
    let origin: Instant = rows[0].1.origin;
    let coordinate = |reading: Instant| -> Result<u64, Failure> {
        nanos(
            reading
                .checked_duration_since(origin)
                .ok_or(Failure::Deadline)?,
        )
    };
    let publication: u64 = coordinate(at)?;
    let mut ends: [u64; 3] = [0; 3];
    for (end, span) in ends.iter_mut().zip(remaining) {
        *end = publication
            .checked_add(nanos(span)?)
            .ok_or(Failure::Deadline)?;
    }
    let footer: [u64; 6] = [
        publication,
        coordinate(deadline)?,
        coordinate(mapping_end)?,
        ends[0],
        ends[1],
        ends[2],
    ];
    let path: &str = if acceptance {
        "/work/series.observations"
    } else {
        "/work/receive.observations"
    };
    let mut out: File = File::create_new(path).map_err(|_| Failure::Control)?;
    for (published, row) in rows {
        assert!(row.origin == origin, "changed chart");
        let reference: ExperimentalReferenceNs = published.reference();
        let midpoint: u64 = reference
            .whole_nanoseconds()
            .checked_mul(2)
            .and_then(|whole: u64| whole.checked_add(u64::from(reference.has_half_nanosecond())))
            .ok_or(Failure::Control)?;
        let placement: [u64; 6] = [
            u64::try_from(published.serial()).map_err(|_| Failure::Control)?,
            u64::from(row.same_association),
            published.send_ns(),
            published.read_ns(),
            midpoint,
            published.received_ns(),
        ];
        for tick in placement.into_iter().chain(row.ticks) {
            out.write_all(&tick.to_le_bytes())
                .map_err(|_| Failure::Control)?;
        }
        out.write_all(&published.phase().to_le_bytes())
            .map_err(|_| Failure::Control)?;
        out.write_all(&row.wall_ns.to_le_bytes())
            .map_err(|_| Failure::Control)?;
        for term in row
            .peer
            .into_iter()
            .chain([published.distance()])
            .chain(row.root)
            .chain([published.root_distance()])
        {
            out.write_all(&term.to_le_bytes())
                .map_err(|_| Failure::Control)?;
        }
    }
    for tick in footer {
        out.write_all(&tick.to_le_bytes())
            .map_err(|_| Failure::Control)?;
    }
    out.sync_all().map_err(|_| Failure::Control)
}
