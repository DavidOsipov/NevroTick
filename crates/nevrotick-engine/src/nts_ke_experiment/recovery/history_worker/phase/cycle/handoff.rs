// SPDX-License-Identifier: GPL-2.0-only
//! Exercise the original measurement chart independently of receipt age,
//! projection and worker cutoffs. Every trial owns its own joined worker.

use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::super::{ProcessAdmission, Readback, ReturnTrial, WorkerSlot, poll};
use super::{
    Check, Delivery, Failure, HistoryClock, ManagedProtectedCataloguePairReport, PassProbe,
    PhaseLeases, ProtectedOperatorObservation, ReferenceTurn, RefreshTrial,
    SourceConfigurationSnapshot, SourcePolicyAuthority, acquisition, issue, next_frames,
    operator_catalogue, phase_leases, phase_probe,
};
use crate::nts_ke_experiment::managed_preview::CatalogueRead;
use crate::{
    ManagedProtectedCatalogueReport, ProtectedCorrectionObservation, ProtectedHistoryError,
    ProtectedReceiptAdmission,
};
use time_core::{
    FixtureConditionedCombination, FixtureFrequencyError, FixtureOperatorSupport,
    FixtureTerminalFeedback,
};
use time_domain::MonotonicNs;

const TICK: Duration = Duration::from_nanos(1);

/// Issue a real movement on the short chart. Each sample still visits the
/// original locks. Only the two readings after the close are scripted here.
/// # Errors
/// Propagate acquisition, settlement or missing report errors.
/// # Panics
/// Require the original four submissions, one effect and a single release.
fn measure(
    probe: &PassProbe<'_>,
    clock: &HistoryClock,
    (jobs, later): (
        Vec<Option<super::HistoryMappingLease>>,
        &[Arc<super::HistoryMappingOwner>],
    ),
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    delivery: Delivery,
    accounting: Instant,
) -> Result<ProtectedOperatorObservation, Failure> {
    let position: Cell<usize> = Cell::new(2);
    let charged: Cell<bool> = Cell::new(false);
    let reads: Cell<usize> = Cell::new(0);
    let published: Instant = accounting.checked_add(TICK).ok_or(Failure::Deadline)?;
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        Some(ReturnTrial::Refresh(RefreshTrial::Equal)),
        jobs,
        Some(
            &|report: &ProtectedOperatorObservation, turn: Option<ReferenceTurn<'_, '_>>| -> () {
                if let Some(loan) = turn {
                    assert!(!charged.replace(true));
                    let settle = || -> Check {
                        issue(
                            probe,
                            later,
                            &clock.reference,
                            report,
                            loan.initial().ok_or("initial loan")?,
                            delivery,
                        )
                    };
                    let result: Check = settle();
                    assert!(result.is_ok(), "settlement {result:?}");
                }
            },
        ),
        &mut |edge: CatalogueRead| -> Instant {
            let at: Instant = acquisition::read(probe, later, position.get(), edge);
            match edge {
                CatalogueRead::Closing if position.get() < 4 => {
                    position.set(position.get() + 1);
                    at
                }
                CatalogueRead::Accounting => {
                    assert_eq!(reads.replace(1), 0);
                    accounting
                }
                CatalogueRead::Handoff => {
                    assert_eq!(reads.replace(2), 1);
                    published
                }
                _ => at,
            }
        },
        &mut |_: Option<&FixtureConditionedCombination>,
              _: Option<&FixtureOperatorSupport>|
         -> () {},
    )?;
    assert_eq!((sent, charged.get()), (4, true));
    acquisition::check_pair(&pair, None)?;
    let report: ProtectedOperatorObservation = pair
        .second()
        .and_then(ManagedProtectedCatalogueReport::operator_decision)
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert!(published < probe.cutoff && report.checked_at() < accounting);
    assert!(clock.reference.domain().end() < report.earliest_input_cutoff());
    assert_eq!(reads.get(), 1 + usize::from(report.correction().is_some()));
    Ok(report)
}

/// Reconstruct ages from the known distance to the fixed chart end.
/// # Errors
/// Propagate reversed coordinates or a missing receipt on a valid read.
/// # Panics
/// The last tick is inclusive. Each read must use its own instant.
fn check_ages(
    report: &ProtectedOperatorObservation,
    observed_at: MonotonicNs,
    through: MonotonicNs,
    (at, handoff, end): (Instant, Instant, Instant),
) -> Result<(), Failure> {
    // The absolute domain end and the acknowledgement share coordinates.
    // Derive the expected receipt age independently of the Engine origin.
    let until_end: u64 = through
        .duration_since(observed_at)
        .map_err(|_| Failure::Control)?
        .nanoseconds();
    for (sampled, observation) in [
        (at, report.correction()),
        (handoff, report.correction_at_handoff()),
    ] {
        // On Windows the duration calculation can round a small reversal
        // down to zero. Test the order independently of elapsed time.
        if sampled > end {
            assert_eq!(observation, None);
            continue;
        }
        let remaining: Duration = end
            .checked_duration_since(sampled)
            .ok_or(Failure::Control)?;
        let Some(ProtectedCorrectionObservation::Acknowledged {
            ordinal: actual,
            receipt_age,
            movement_age: Some(since_end),
            ..
        }) = observation
        else {
            return Err(Failure::Control);
        };
        assert_eq!(actual.get(), 41);
        assert_eq!(
            u128::from(receipt_age.nanoseconds()) + remaining.as_nanos(),
            u128::from(until_end)
        );
        assert!(since_end >= receipt_age);
    }
    Ok(())
}

/// Compare the last usable sample and its neighbors on an otherwise healthy
/// refresh. The delayed acknowledgement has no reserved continuation.
/// # Errors
/// Preserve any missing bound, original acknowledgement or issuer.
/// # Panics
/// Confirmed movement is irreversible even if its chart cannot be handed on.
fn boundary(
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    reading: Duration,
    delivery: Delivery,
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let original: Arc<HistoryClock> =
        super::super::super::super::persistent_source::history_clock()?;
    let start: Instant = Instant::now();
    let end: Instant = start
        .checked_add(Duration::from_millis(300))
        .ok_or(Failure::Deadline)?;
    let clock: Arc<HistoryClock> = poll::clock_until(&authority, &positions[0], &original, end)?;
    let passes: PhaseLeases = phase_leases(&positions, &clock)?;
    let mut probe: PassProbe<'_> =
        phase_probe(&authority, &positions, &passes.issuers, passes.cutoff);
    probe.accounting = Some(Readback::Elapsed(Duration::from_millis(32)));
    let at: Instant = start.checked_add(reading).ok_or(Failure::Deadline)?;
    let handoff: Instant = at.checked_add(TICK).ok_or(Failure::Deadline)?;
    let report: ProtectedOperatorObservation = measure(
        &probe,
        &clock,
        (passes.jobs, &passes.later),
        owners,
        delivery,
        at,
    )?;
    let age: Option<time_domain::MonotonicDurationNs> = report.oldest_supporter_age_at_handoff();
    if handoff > end {
        assert!(age.is_none());
    } else {
        let since_close: Duration = handoff
            .checked_duration_since(report.checked_at())
            .ok_or(Failure::Deadline)?;
        let original: u64 = report
            .oldest_supporter_age_at_close()
            .ok_or(Failure::Control)?
            .nanoseconds();
        assert_eq!(
            age.map(|value: time_domain::MonotonicDurationNs| u128::from(value.nanoseconds())),
            Some(u128::from(original) + since_close.as_nanos())
        );
    }
    let (ordinal, observed_at, prediction): (
        std::num::NonZeroU64,
        MonotonicNs,
        Result<time_core::FixtureSettledPrediction, FixtureFrequencyError>,
    ) = {
        let feedback: &FixtureTerminalFeedback =
            &clock.terminal().ok_or(Failure::Control)?.feedback;
        let FixtureTerminalFeedback::Settled {
            ordinal,
            observed_at,
            replacement: Some(_),
            prediction: Some(prediction),
            ..
        } = feedback
        else {
            return Err(Failure::Control);
        };
        (*ordinal, *observed_at, *prediction)
    };
    assert_eq!(ordinal.get(), 41);
    let through: MonotonicNs = clock.reference.domain().end();
    let frames: time_core::FixtureChartFrames = next_frames(43, 47)?;
    if delivery == Delivery::DelayedBrief {
        assert!(observed_at > through);
        assert_eq!(
            prediction.err(),
            Some(FixtureFrequencyError::QueryOutsideDomain)
        );
        assert_eq!(
            clock.successor(&authority, frames).err(),
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        );
        assert_eq!(report.correction(), None);
        assert_eq!(report.correction_at_handoff(), None);
        return Ok(());
    }
    assert!(observed_at < through && prediction.is_ok());
    check_ages(&report, observed_at, through, (at, handoff, end))?;
    let issue_next = |sample: Instant| -> Result<Arc<HistoryClock>, ProtectedReceiptAdmission> {
        clock.issue_successor(&authority, frames, Some((&positions, sample)))
    };
    if handoff <= end {
        let next: Arc<HistoryClock> = issue_next(handoff).map_err(|_| Failure::Control)?;
        assert_eq!(next.reference.domain(), clock.reference.domain());
        super::check_successor(&next, &positions)?;
        assert_eq!(
            issue_next(handoff).err(),
            Some(ProtectedReceiptAdmission::HistoryDuplicate)
        );
    } else {
        assert_eq!(
            issue_next(handoff).err(),
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        );
        assert_eq!(
            issue_next(end).err(),
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        );
    }
    Ok(())
}

/// # Errors
/// Preserve actual setup and settlement failures.
/// # Panics
/// One nanosecond beyond the inclusive end cannot release a successor.
#[test]
fn history_worker_checks_both_readings_on_the_original_chart() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    // The handoff always follows the accounting read by one nanosecond.
    for ((slot, claim), at) in
        SLOTS
            .iter()
            .zip(&CLAIMS)
            .zip([299_999_998, 299_999_999, 300_000_000, 300_000_001])
    {
        boundary((slot, claim), Duration::from_nanos(at), Delivery::Continue)?;
    }
    Ok(())
}

/// # Errors
/// Propagate any earlier loss of measurement or clock custody.
/// # Panics
/// No standalone measurement clock can start from a late acknowledgement.
#[test]
fn history_worker_rejects_a_successor_after_late_acknowledgement() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    boundary(
        (&SLOT, &CLAIM),
        Duration::from_millis(600),
        Delivery::DelayedBrief,
    )
}

/// Ask for ordered combination without supplying either mapping. The first
/// comparison still checks every original receipt under policy and power.
/// # Errors
/// Preserve either failed submission or an unexpected comparison.
/// # Panics
/// This is absent mapping, not a replacement of an earlier collection.
#[test]
fn history_worker_reports_unmapped_initial_score_acquisition() -> Result<(), Failure> {
    use super::super::PassDecision;
    use time_core::{FixtureConditionedError, QuorumError};
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    // Both jobs precede the comparison. Only a feasible quorum permits
    // the second sample with the entire population under custody.
    for ((slot, claim), quorum) in SLOTS.iter().zip(&CLAIMS).zip([2, 3]) {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22])?;
        let cutoff: Instant = Instant::now()
            .checked_add(Duration::from_secs(2))
            .ok_or(Failure::Deadline)?;
        let mut probe: PassProbe<'_> = phase_probe(&authority, &positions, &[], cutoff);
        probe.decision = PassDecision::Compare(quorum);
        let mut reads: Vec<CatalogueRead> = Vec::new();
        let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
            (slot, claim),
            Some(ReturnTrial::Refresh(RefreshTrial::Equal)),
            vec![None, None],
            None,
            &mut |edge: CatalogueRead| -> Instant {
                if edge == CatalogueRead::Closing {
                    probe.assert_population_gates();
                }
                reads.push(edge);
                Instant::now()
            },
            &mut |estimate: Option<&FixtureConditionedCombination>,
                  support: Option<&FixtureOperatorSupport>|
             -> () {
                assert!(estimate.is_none() && support.is_none());
            },
        )?;
        assert_eq!(sent, 2);
        let pass: &ManagedProtectedCatalogueReport = pair.first();
        if quorum == 2 {
            assert_eq!(
                pass.operator_decision(),
                Some(Err(ProtectedHistoryError::MappingUnavailable))
            );
            assert_eq!(reads, [CatalogueRead::Projection, CatalogueRead::Closing]);
        } else {
            assert_eq!(
                pass.operator_decision(),
                Some(Err(ProtectedHistoryError::Core(
                    FixtureConditionedError::Quorum(QuorumError::InsufficientWorkingGroups)
                )))
            );
            assert_eq!(reads, [CatalogueRead::Projection]);
        }
        assert!(pass.interruption().is_none() && pass.idle_interruption().is_none());
        assert!(pass.power_unregistration_error().is_none() && pair.second().is_none());
        assert_eq!(pass.series().len(), 2);
        for member in pass.series() {
            assert!(member.evidence().is_none());
        }
    }
    Ok(())
}
