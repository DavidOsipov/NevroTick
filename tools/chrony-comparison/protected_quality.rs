// SPDX-License-Identifier: GPL-2.0-only
//! Include as a private Linux child of the KE worker tests in a disposable copy.
//! All four receiving decisions still refuse admission. This historical comparison
//! may reveal the local date through its phase. Keep every output private.

#![forbid(unsafe_code)]

use std::{
    fs::File,
    io::Write,
    num::NonZeroU32,
    ptr,
    time::{Duration, Instant},
};

use super::{
    ConditionalQuality, DeclaredQualityAssumptions, ExperimentalProfile, Failure,
    ManagedProtectedPairReport, ManagedProtectedReport, MeasurementRefusal, PairConfigurations,
    PairResumeDelivery, ProcessAdmission, ProtectedReceiptAdmission, ReceiptTiming, WorkerSlot,
    assert_pair_declaration, loopback_quality_assumptions, observe_managed_pair,
    original_receipt_timing, valid_loopback_measurement_profile,
};
use crate::{ExperimentalReferenceNs, ManagedProtectedReceipt, ManagedProtectedTerminal};

/// Propagate setup, clock and comparison errors without serializing their inputs.
type Check<T> = Result<T, Failure>;

/// Retain each original leg with the pair coordinate and its own terminal-age evidence.
struct Leg<'a> {
    /// Actual history after the guarded join.
    receipt: &'a ManagedProtectedReceipt,
    /// Nominal midpoint on the shared chart.
    reference: ExperimentalReferenceNs,
    /// Age at the final guard of the second job.
    age: Duration,
    /// One-based position among all four receipts.
    key: u64,
}

/// Convert an original coordinate to this private chart. No new clock observation.
/// # Errors
/// Refuse a reversal or a duration beyond the record's unsigned domain.
fn ticks(origin: Instant, at: Instant) -> Check<u64> {
    u64::try_from(
        at.checked_duration_since(origin)
            .ok_or(Failure::Control)?
            .as_nanos(),
    )
    .map_err(|_| Failure::Control)
}

/// Encode one accepted conditional calculation as 128 bytes for the offline replay.
/// # Errors
/// Require the exact receipt and its coordinates before constructing any bytes.
/// # Panics
/// Expose crossed timing, association or distance operands to the experiment.
fn record(
    origin: Instant,
    first: &ManagedProtectedReceipt,
    leg: &Leg<'_>,
    value: &ConditionalQuality<'_, ManagedProtectedReceipt>,
) -> Check<[u8; 128]> {
    if !ptr::eq(value.original_receipt(), leg.receipt) {
        return Err(Failure::Control);
    }
    let association: u64 = if first.same_ke_association(leg.receipt) {
        1
    } else {
        2
    };
    let timing: ReceiptTiming = original_receipt_timing(leg.receipt.original_worker_history())?;
    let start: u64 = ticks(origin, timing.captures[0].0)?;
    let lead: u64 = ticks(origin, timing.captures[2].0)?;
    let trailing: u64 = ticks(origin, timing.captures[2].2)?;
    let midpoint: u64 = leg
        .reference
        .whole_nanoseconds()
        .checked_mul(2)
        .and_then(|whole: u64| whole.checked_add(u64::from(leg.reference.has_half_nanosecond())))
        .ok_or(Failure::Control)?;
    assert_eq!(start.checked_add(lead), Some(midpoint));
    let age_ns: u64 = u64::try_from(leg.age.as_nanos()).map_err(|_| Failure::Control)?;
    let joined: u64 = trailing.checked_add(age_ns).ok_or(Failure::Control)?;
    let delay: f64 = value.adjusted_delay_seconds();
    let dispersion: f64 = value.peer_dispersion_seconds();
    let root_delay: f64 = value.root_delay_seconds();
    let root_dispersion: f64 = value.root_dispersion_seconds();
    let peer: f64 = value.peer_distance_seconds();
    let root: f64 = value.root_distance_seconds();
    assert_eq!((delay / 2.0 + dispersion).to_bits(), peer.to_bits());
    assert_eq!(
        (root_delay / 2.0 + root_dispersion).to_bits(),
        root.to_bits()
    );
    assert!(peer < root);
    let mut bytes: [u8; 128] = [0; 128];
    let mut out: &mut [u8] = &mut bytes;
    for field in [
        leg.key,
        association,
        start,
        lead,
        midpoint,
        trailing,
        age_ns,
        joined,
    ] {
        out.write_all(&field.to_le_bytes())
            .map_err(|_| Failure::Control)?;
    }
    out.write_all(&value.nominal_phase().numerator().to_le_bytes())
        .map_err(|_| Failure::Control)?;
    for field in [peer, delay, dispersion, root_delay, root_dispersion, root] {
        out.write_all(&field.to_le_bytes())
            .map_err(|_| Failure::Control)?;
    }
    assert_eq!(out, []);
    Ok(bytes)
}

/// Match all four age operands to their actual trailing receive on this chart.
/// # Errors
/// Refuse missing references, inconsistent power evidence or time arithmetic failure.
/// # Panics
/// Reject shifted ages and any inadvertent change in production admission.
fn paired_legs<'a>(
    pair: &ManagedProtectedPairReport,
    [first, second, third, last]: [&'a ManagedProtectedReceipt; 4],
) -> Check<[Leg<'a>; 4]> {
    let closing: Instant = original_receipt_timing(last.original_worker_history())?
        .accepted_at
        .checked_add(last.acceptance_to_join_delay().ok_or(Failure::Control)?)
        .ok_or(Failure::Control)?;
    let [[r1, r2], [r3, r4]]: [[ExperimentalReferenceNs; 2]; 2] = pair
        .nominal_references()
        .map_err(|_| Failure::Control)?
        .ok_or(Failure::Control)?;
    let [[t1, t2], [t3, t4]]: [[Duration; 2]; 2] =
        pair.receive_ages_at_pair_join().ok_or(Failure::Control)?;
    let legs: [Leg<'_>; 4] = [
        (first, r1, t1, 1),
        (second, r2, t2, 2),
        (third, r3, t3, 3),
        (last, r4, t4, 4),
    ]
    .map(
        |(receipt, reference, age, key): (
            &'a ManagedProtectedReceipt,
            ExperimentalReferenceNs,
            Duration,
            u64,
        )| Leg {
            receipt,
            reference,
            age,
            key,
        },
    );
    for leg in &legs {
        assert_eq!(
            leg.receipt.admission(),
            ProtectedReceiptAdmission::SourceScaleUnknown
        );

        let original: ReceiptTiming =
            original_receipt_timing(leg.receipt.original_worker_history())?;
        assert_eq!(
            leg.age.as_nanos(),
            u128::from(ticks(original.captures[2].2, closing)?)
        );
    }
    Ok(legs)
}

/// Compare a shared configuration with its two genuine associations before replay.
/// # Errors
/// Propagate the original worker and calculation failures and any private I/O failure.
/// # Panics
/// Fail on a changed refusal, age, receipt, original ownership or resource disposition.
#[test]
fn protected_pair_private_observations() -> Check<()> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let narrow: ExperimentalProfile =
        ExperimentalProfile::new(0x2233_4456, u64::from(u32::MAX), 29_000_000_000)
            .map_err(|_| Failure::Control)?;
    let pair: ManagedProtectedPairReport = observe_managed_pair(
        &SLOT,
        &ADMISSION,
        PairConfigurations::Shared,
        PairResumeDelivery::None,
        |_| Ok(()),
        [Some(valid_loopback_measurement_profile()?), Some(narrow)],
    )?;
    assert_eq!(pair.power_unregistration_error(), Some(NonZeroU32::MIN));
    let a: &ManagedProtectedReport = pair.first();
    let b: &ManagedProtectedReport = pair
        .second()
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    assert_pair_declaration(a, [Ok(30_000_000_000); 2])?;
    assert_pair_declaration(
        b,
        [Err(MeasurementRefusal::EraNoCandidate), Ok(29_000_000_000)],
    )?;
    let (ManagedProtectedTerminal::Ordinary(second), ManagedProtectedTerminal::Ordinary(last)) =
        (a.terminal(), b.terminal())
    else {
        return Err(Failure::Control);
    };
    let first: &ManagedProtectedReceipt = a.first().ok_or(Failure::Control)?;
    let third: &ManagedProtectedReceipt = b.first().ok_or(Failure::Control)?;
    assert!(first.same_ke_association(second) && third.same_ke_association(last));
    assert!(!second.same_ke_association(last));
    let origin: Instant = pair.original_pair_chart().origin;
    let legs: [Leg<'_>; 4] = paired_legs(&pair, [first, second, third, last])?;
    let broad: DeclaredQualityAssumptions = loopback_quality_assumptions(131_072.0)?;
    let mut records: [[u8; 128]; 3] = [[0; 128]; 3];
    for ((out, leg), calculation) in records.iter_mut().zip([&legs[0], &legs[1], &legs[3]]).zip([
        a.first_quality(&broad),
        a.terminal_quality(&broad),
        b.terminal_quality(&broad),
    ]) {
        let quality: ConditionalQuality<'_, ManagedProtectedReceipt> = calculation
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        assert!(matches!(
            record(origin, first, &legs[2], &quality),
            Err(Failure::Control)
        ));
        *out = record(origin, first, leg, &quality)?;
    }
    let mut sink: File =
        File::create_new("/work/protected.observations").map_err(|_| Failure::Control)?;
    sink.write_all(records.as_flattened())
        .map_err(|_| Failure::Control)?;
    sink.sync_all().map_err(|_| Failure::Control)
}
