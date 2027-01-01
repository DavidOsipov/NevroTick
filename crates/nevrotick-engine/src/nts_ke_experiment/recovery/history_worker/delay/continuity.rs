// SPDX-License-Identifier: GPL-2.0-only
//! Reacquire the same declared path through the real protected worker.
//! Fixed authenticated replies and controlled clocks confer no timing authority.

use std::cmp::Ordering;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use time_core::FixtureDelayRatio;

use super::{
    ExcessPeerDelay, Failure, ForeignMapping, HistoryDeclaration, HistoryMapping,
    HistoryMappingOwner, ManagedProtectedHistory, ORDINARY, Path, ProcessAdmission,
    ProtectedReceiptAdmission, RAISED, Read, Replies, SPIKE, WorkerSlot, await_processing_floor,
    history_clock, path_mapping,
};

/// Start a new issuer with the requested rule. Keep generation 17 unless
/// the trial explicitly orders a path change. Never replace the stored fit.
/// # Errors
/// Preserve an invalid mapping, multiplier or revision as a fixture failure.
fn reissue(path: &mut Path, generation: u64, multiplier: Option<f64>) -> Result<(), Failure> {
    let rule: Option<FixtureDelayRatio> = multiplier
        .map(FixtureDelayRatio::new)
        .transpose()
        .map_err(|_| Failure::Control)?;
    let evidence: HistoryMapping = path_mapping(&path.position, &path.clock, generation, false)?
        .redeclare(|input: &mut HistoryDeclaration| -> () { input.delay_ratio = rule })
        .map_err(|_| Failure::Control)?;
    path.issuer = Arc::new(HistoryMappingOwner::new(
        NonZeroU64::new(23).ok_or(Failure::Control)?,
        evidence,
    ));
    Ok(())
}

/// An opening from a previous job has serial one but the wrong association.
/// No omitted, reordered, repeated or foreign opening can consume the pair.
/// # Errors
/// Preserve fixture, sender, publication and worker retirement failures.
#[test]
fn history_worker_requires_the_original_pair_opener() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &CLAIM)?;
    path.warm()?;
    // The opener contributes no row. Its job starts one QPC tick before
    // the prior close while both packets remain strictly after that close.
    path.pair(
        &ORDINARY,
        Read::Boundary(|job, qpc, wall| {
            job.brackets[0] = crate::clock_capture::JobClockBracket::fixture(
                NonZeroU64::MIN,
                [qpc - 1, qpc],
                wall,
            );
            job.brackets[1] = crate::clock_capture::JobClockBracket::fixture(
                NonZeroU64::MIN,
                [qpc + 16, qpc + 17],
                wall + 16,
            );
        }),
        None,
        Err(ProtectedReceiptAdmission::Deadline),
    )?;
    // A refusal must not advance the saved donor edge into the retry.
    let foreign: Arc<ManagedProtectedHistory> = path.pair(&ORDINARY, Read::Now, None, Ok(0.25))?;
    path.pair(&ORDINARY, Read::Challenge(&foreign), None, Ok(0.25))?;
    Ok(())
}

/// Open a two-request job across the last live cutoff. Its first send
/// bracket ends two ticks after it starts. Only the terminal is a new row.
/// # Errors
/// Refuse a lost donor, unrepresentable edge or failed acquisition.
/// # Panics
/// Require both ledgers and retained history on refusal. Count only actual
/// terminal contributions in the new six-sample window.
#[test]
fn history_worker_times_pair_restart_from_opener() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    let tick: Duration = Duration::from_nanos(1);
    let trials: [(Ordering, &'static Replies, f64); 4] = [
        (Ordering::Less, &RAISED, 0.3125),
        (Ordering::Equal, &RAISED, 0.3125),
        (Ordering::Greater, &RAISED, 0.3125),
        (Ordering::Greater, &SPIKE, 0.375),
    ];
    for ((edge, sixth, half), (slot, claim)) in trials.into_iter().zip(SLOTS.iter().zip(&CLAIMS)) {
        let mut path: Path = Path::new(slot, claim)?;
        let earliest: Instant = path.warm()?;
        let end: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
        let start: Instant = match edge {
            Ordering::Less => end.checked_sub(tick).ok_or(Failure::Deadline)?,
            Ordering::Equal => end,
            Ordering::Greater => end.checked_add(tick).ok_or(Failure::Deadline)?,
        };
        assert!(earliest < start);
        await_processing_floor(
            end.checked_sub(Duration::from_millis(200))
                .ok_or(Failure::Deadline)?,
        )?;
        if edge != Ordering::Greater {
            path.pair(
                &RAISED,
                Read::Send(start),
                None,
                Err(ProtectedReceiptAdmission::Deadline),
            )?;
            continue;
        }
        path.pair(&RAISED, Read::Send(start), None, Ok(0.3125))?;
        for _ in 0..2 {
            path.pair(&RAISED, Read::Now, None, Ok(0.3125))?;
        }
        // A spike in the sixth slot still warms the window. An extra
        // contribution from an opener would screen this row too soon.
        path.run(
            [&RAISED, &RAISED, sixth],
            Read::Now,
            Ok((0, [0.3125, 0.3125, half])),
        )?;
        // Only one new contributor. A missing donor would accept it.
        path.pair(&SPIKE, Read::Now, None, Err(ExcessPeerDelay))?;
        path.run([&SPIKE; 3], Read::Now, Err(ExcessPeerDelay))?;
        path.pair(&RAISED, Read::Now, None, Ok(0.3125))?;
    }
    Ok(())
}

/// Lose every donor, then try switching the same path to no rule, a
/// tighter rule or a one-ULP relaxation on a new issuer.
/// # Errors
/// Refuse any setup or worker failure.
/// # Panics
/// Require no replacement until the original multiplier returns and
/// require a new sample window before the next spike can be refused.
#[test]
fn history_worker_keeps_declared_ratio_after_expiry() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &CLAIM)?;
    path.warm()?;
    let end: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
    await_processing_floor(
        end.checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?,
    )?;
    // Expired donors cannot supply delays. The same clock still has to agree.
    path.run(
        [&RAISED; 3],
        Read::Boundary(|job, _, _| job.adjustment.adjustment += 1_u64 << 32),
        Err(ProtectedReceiptAdmission::NativeAdjustmentChanged),
    )?;
    for rule in [None, Some(1.0), Some(1.125_f64.next_up()), Some(2.0)] {
        reissue(&mut path, 17, rule)?;
        path.run([&RAISED; 3], Read::Now, Err(ForeignMapping))?;
        path.pair(&RAISED, Read::Now, None, Err(ForeignMapping))?;
    }
    reissue(&mut path, 17, Some(1.125))?;
    for _ in 0..2 {
        path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))?;
    }
    path.run([&SPIKE; 3], Read::Now, Err(ExcessPeerDelay))?;
    reissue(&mut path, 18, Some(2.0))?;
    path.run([&SPIKE; 3], Read::Now, Ok((0, [0.375; 3])))
}

/// A new clock allocation alone neither retires live donors nor changes policy.
/// # Errors
/// Refuse an unavailable predecessor, cutoff or worker.
/// # Panics
/// Check live refusal, expiry with the old policy, no donor transfer,
/// and the generation floor even while filtering is disabled.
#[test]
fn history_worker_retains_delay_path_across_clock_change() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &CLAIM)?;
    let first: Instant = path.warm()?;
    let end: Instant = path.previous.as_ref().ok_or(Failure::Control)?.ends[2];
    path.clock = history_clock()?;
    reissue(&mut path, 17, Some(1.125))?;
    path.run([&RAISED; 3], Read::Now, Err(ForeignMapping))?;
    assert!(Instant::now() < first);
    await_processing_floor(
        end.checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?,
    )?;
    reissue(&mut path, 17, None)?;
    path.run([&RAISED; 3], Read::Now, Err(ForeignMapping))?;
    reissue(&mut path, 17, Some(1.125))?;
    path.run([&RAISED; 3], Read::Now, Ok((0, [0.3125; 3])))?;
    path.clock = history_clock()?;
    reissue(&mut path, 18, None)?;
    // A distinct accepted chart has its own clock readings.
    path.run(
        [&RAISED; 3],
        Read::Boundary(|job, _, _| job.adjustment.adjustment += 1_u64 << 32),
        Ok((0, [0.3125; 3])),
    )?;
    path.clock = history_clock()?;
    reissue(&mut path, 17, None)?;
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;
    reissue(&mut path, 18, Some(1.125))?;
    path.run([&ORDINARY; 3], Read::Now, Err(ForeignMapping))?;
    reissue(&mut path, 18, None)?;
    path.run([&ORDINARY; 3], Read::Now, Ok((0, [0.25; 3])))
}

/// Hold the original rule even on a nonvoting triplet.
/// # Errors
/// Reject a failed worker or cutoff.
/// # Panics
/// The missing stamp must not authorize a different rule or renew history.
#[test]
fn history_worker_checks_delay_rule_for_expired_absence() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let mut path: Path = Path::new(&SLOT, &CLAIM)?;
    path.pair(&ORDINARY, Read::Now, None, Ok(0.25))?;
    let end: Instant = path.singleton()?.2;
    reissue(&mut path, 17, None)?;
    path.missing(
        end.checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?,
        Err(ForeignMapping),
    )?;
    reissue(&mut path, 17, Some(1.125))?;
    let next: Instant = Instant::now()
        .checked_add(Duration::from_millis(20))
        .ok_or(Failure::Deadline)?;
    path.missing(next, Ok(()))
}
