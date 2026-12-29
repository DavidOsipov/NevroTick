// SPDX-License-Identifier: GPL-2.0-only
//! A retained fit must have expired before the actual first send of a new
//! incomplete triplet. Observe the original slot before the next pass starts.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::super::persistent_source::history_clock;
use super::super::{
    Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner, ManagedProtectedReceipt,
    ManagedProtectedTerminal, ManagedWorker, OpeningRequest, PassCalculation, PassDecision,
    PassEpoch, PassProbe, PassTrial, PassWorker, ProcessAdmission, RateSample, ReturnTrial,
    SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicyError,
    SupportRenewal, WorkerSlot, assert_quorum, check_epoch_prefix, check_fresh_jobs,
    check_pass_jobs, check_same_epoch, check_series_evidence, collect_with_decision, forecast,
    observe_return, operator_catalogue, pass_epochs, pass_leases, pass_leases_with, run_renewal,
};
use super::{MissingStamp, approach_cutoff, check_population, last_valid};
use crate::nts_ke_experiment::managed_preview::CatalogueRead::{self, Closing, Projection};
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ProtectedAgreementKind,
    ProtectedHistoryError, ProtectedReceiptAdmission, SoftwareClock, SourcePolicySnapshot,
};

/// Each case starts with a new catalogue, owner and measured association.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Trial {
    Before,
    Equal,
    Return(u8),
    Withdraw,
    OtherClock,
    OtherRevision,
    Short,
    ShortWithdraw,
    NoAnchor,
}

/// Check the first job's retained debit and evidence at the pass boundary.
/// # Errors
/// Preserve missing job, terminal or policy input.
/// # Panics
/// The leading capture must match the script, even if the trailing capture
/// and both later requests occur after the last valid instant.
fn check_gap(
    pass: &ManagedProtectedCatalogueReport,
    leading: Instant,
    through: Instant,
    before: &SourcePolicySnapshot,
    after: &SourcePolicySnapshot,
) -> Result<(), Failure> {
    let series: &crate::ManagedProtectedSeriesReport = &pass.series()[0];
    let first: &ManagedProtectedReceipt = series.first().ok_or(Failure::Control)?;
    let capture: SoftwareClock = first.application_clock_captures()[0];
    assert!(capture.monotonic() == leading && capture.monotonic_after() > through);
    let middle: &ManagedProtectedReceipt = series.middle().ok_or(Failure::Control)?;
    assert!(middle.application_clock_captures()[0].monotonic() > through);
    let ManagedProtectedTerminal::Ordinary(last) = series.terminal() else {
        return Err(Failure::Control);
    };
    super::super::delay::check_debit(last, before, after, 3)
}

/// Keep each original issuer alive for both observation and withdrawal.
fn issuers(leases: &[Option<HistoryMappingLease>]) -> Vec<Arc<HistoryMappingOwner>> {
    leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect()
}

/// Vary exactly one coordinate of the warm mapping or retain it.
/// # Errors
/// Propagate an invalid clock or failed controlled lease.
fn gap_leases(
    positions: &[SourceConfigurationSnapshot],
    clock: &Arc<HistoryClock>,
    interval: std::ops::Range<Instant>,
    gap: PassTrial,
    trial: Trial,
) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
    let pass_clock: Arc<HistoryClock> = if trial == Trial::OtherClock {
        history_clock()?
    } else {
        Arc::clone(clock)
    };
    let revision: u64 = if trial == Trial::OtherRevision {
        24
    } else {
        23
    };
    pass_leases_with(
        positions,
        &pass_clock,
        interval,
        gap,
        revision,
        |_: usize, _: &HistoryMappingOwner| -> () {},
    )
}

/// Run the missing triplet and, only after a checked decision, a fully
/// measured pass on the same worker and provider. The first committed
/// catalogue belongs to a separate invocation with the same installed policy.
/// # Errors
/// Reject invalid fixture setup or unavailable worker inputs.
/// # Panics
/// Require the original fit and charges, exact refusal or nonvoting role,
/// fixed quorum and withdrawal authority. Inspect all jobs and cleanup.
fn exercise(
    trial: Trial,
    slots: &'static [WorkerSlot; 2],
    claims: &'static [ProcessAdmission; 2],
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let q: u8 = match trial {
        Trial::Return(minimum) => minimum,
        Trial::Short | Trial::ShortWithdraw => 5,
        _ => 3,
    };
    let decision: PassDecision = if q == 5 {
        PassDecision::Insufficient(q)
    } else {
        PassDecision::Compare(q)
    };
    let warm: ManagedProtectedCatalogueReport = collect_with_decision(
        &authority,
        &positions,
        &clock,
        PassTrial::Complete,
        (&slots[0], &claims[0]),
        PassDecision::Compare(3),
    )?;
    assert_quorum(&warm, Some((3, ProtectedAgreementKind::Witnessed)));
    let prior: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    let through: Instant = if trial == Trial::NoAnchor {
        last_valid(warm.series().last().ok_or(Failure::Control)?)?
    } else {
        last_valid(&warm.series()[0])?
    };
    let tick: Duration = Duration::from_nanos(1);
    let leading: Instant = match trial {
        Trial::Before => through.checked_sub(tick),
        Trial::Equal => Some(through),
        _ => through.checked_add(tick),
    }
    .ok_or(Failure::Deadline)?;
    approach_cutoff(through)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let missing: MissingStamp = if trial == Trial::NoAnchor {
        MissingStamp::AcrossCatalogue(leading)
    } else {
        MissingStamp::At(leading)
    };
    let gap: PassTrial = missing.opening(leading, &[], None);
    let mut leases: Vec<Option<HistoryMappingLease>> =
        gap_leases(&positions, &clock, start..cutoff, gap, trial)?;
    let owners: Vec<Arc<HistoryMappingOwner>> = issuers(&leases);
    let next: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, PassTrial::Complete)?;
    let fresh: Vec<Arc<HistoryMappingOwner>> = issuers(&next);
    assert_eq!((owners.len(), fresh.len()), (5, 5));
    leases.extend(next);
    let probe: PassProbe<'_> =
        PassProbe::new(&authority, &positions, &owners, gap, decision, cutoff);
    let (pair, saved): (ManagedProtectedCataloguePairReport, Vec<PassEpoch>) = acquire(
        &probe,
        trial,
        (&slots[1], &claims[1]),
        leases,
        &fresh,
        leading,
        through,
    )?;
    let first: &ManagedProtectedCatalogueReport = pair.first();
    if trial == Trial::NoAnchor {
        check_epoch_prefix(&prior, &saved, 0);
        for (gap, original) in first.series().iter().zip(warm.series()) {
            assert_eq!(gap.unmeasured_admission(), Some(Ok(())));
            assert!(
                gap.first()
                    .ok_or(Failure::Control)?
                    .application_clock_captures()[0]
                    .monotonic()
                    > last_valid(original)?
            );
        }
    } else {
        check_charts(&warm, first, trial)?;
        check_same_epoch(&prior[0], &saved[0]);
        check_epoch_prefix(&prior[1..], &saved[1..], 4);
    }
    let current: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    check_decision(trial, q, &positions, &pair, &saved, &current)
}

/// Observe the old mapping on the absent source and the current mapping
/// on all four measured neighbors. The clock labels are equal in both trials.
/// # Errors
/// Reject incomplete series evidence.
/// # Panics
/// A changed mapping must be distinct from a substituted clock allocation.
fn check_charts(
    warm: &ManagedProtectedCatalogueReport,
    current: &ManagedProtectedCatalogueReport,
    trial: Trial,
) -> Result<(), Failure> {
    let prior: time_core::DeclaredObservationContext = warm.series()[0]
        .evidence()
        .ok_or(Failure::Control)?
        .context();
    assert_eq!(prior.mapping_generation().get(), 23);
    for series in &current.series()[1..] {
        let next: time_core::DeclaredObservationContext =
            series.evidence().ok_or(Failure::Control)?.context();
        assert_eq!(next.clock_generation(), prior.clock_generation());
        if trial == Trial::OtherRevision {
            assert_eq!(next.mapping_generation().get(), 24);
        } else {
            assert_eq!(next.mapping_generation(), prior.mapping_generation());
        }
    }
    Ok(())
}

/// Retain the first-pass observations before any reissue. Watch the actual
/// issuer gates at each read, including a withdrawal on the shortage path.
/// # Errors
/// Propagate a lost receipt, policy debit or worker result.
/// # Panics
/// Require exactly the original reads, jobs and retirement for this case.
fn acquire(
    probe: &PassProbe<'_>,
    trial: Trial,
    (slot, claim): (&'static WorkerSlot, &'static ProcessAdmission),
    leases: Vec<Option<HistoryMappingLease>>,
    fresh: &[Arc<HistoryMappingOwner>],
    leading: Instant,
    through: Instant,
) -> Result<(ManagedProtectedCataloguePairReport, Vec<PassEpoch>), Failure> {
    let source: SourceHandle = probe.authority.source(0).map_err(Failure::SourcePolicy)?;
    let peer: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 123));
    let before: SourcePolicySnapshot = source
        .policy_snapshot(peer)
        .map_err(Failure::SourcePolicy)?;
    let mut charged: Option<SourcePolicySnapshot> = None;
    let mut retained: Option<Vec<PassEpoch>> = None;
    let mut reads: Vec<CatalogueRead> = Vec::new();
    let mut prepared: usize = 0;
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        (slot, claim),
        Some(ReturnTrial::Reacquire(PassTrial::Complete)),
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            if reads.is_empty() {
                charged = source.policy_snapshot(peer).ok();
            }
            let at: Instant = observe_return(probe, fresh, &mut reads, &mut retained, edge);
            if trial == Trial::ShortWithdraw && edge == Projection {
                assert_eq!(probe.issuers[0].replace(None), Ok(()));
            }
            at
        },
        &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
              support: Option<&time_core::FixtureOperatorSupport>|
         -> () {
            assert!(estimate.is_none() && support.is_none());
            prepared += 1;
            if trial == Trial::Withdraw {
                assert_eq!(probe.issuers[0].replace(None), Ok(()));
            }
        },
    )?;
    assert_eq!(slot.sealed_count(), Ok(0));
    assert!(
        probe
            .observer
            .get()
            .is_some_and(|target: &Arc<super::super::PowerTarget>| target.prepare().is_ok())
    );
    for owner in probe.issuers.iter().chain(fresh) {
        assert_eq!(Arc::strong_count(owner), 1);
        assert!(!owner.gate_is_held());
    }
    let first: &ManagedProtectedCatalogueReport = pair.first();
    check_pass_jobs(first, probe.positions, probe.trial, 5, None, None)?;
    let saved: Vec<PassEpoch> = retained.ok_or(Failure::Control)?;
    check_gap(
        first,
        leading,
        through,
        &before,
        &charged.ok_or(Failure::Control)?,
    )?;
    let expected: Result<(), ProtectedReceiptAdmission> = match trial {
        Trial::Before | Trial::Equal => Err(ProtectedReceiptAdmission::HistoryPresent),
        Trial::OtherClock | Trial::OtherRevision => Err(ProtectedReceiptAdmission::ForeignMapping),
        Trial::Withdraw
        | Trial::Return(_)
        | Trial::Short
        | Trial::ShortWithdraw
        | Trial::NoAnchor => Ok(()),
    };
    assert_eq!(
        first.series()[0].unmeasured_admission(),
        Some(expected),
        "{trial:?}"
    );
    if matches!(trial, Trial::Return(_)) {
        assert_eq!((sent, prepared), (10, 2));
        assert_eq!(reads, [Projection, Closing, Projection, Closing]);
    } else {
        assert_eq!((sent, reads.as_slice()), (5, &[Projection][..]));
        assert_eq!(prepared, usize::from(trial == Trial::Withdraw));
    }
    Ok((pair, saved))
}

/// Reconcile each reported classification with the actual retained epochs.
/// # Errors
/// Preserve absent decisions or incomplete replacement evidence.
/// # Panics
/// Require a fixed threshold and explicit withdrawal before any new work.
fn check_decision(
    trial: Trial,
    q: u8,
    positions: &[SourceConfigurationSnapshot],
    pair: &ManagedProtectedCataloguePairReport,
    saved: &[PassEpoch],
    current: &[PassEpoch],
) -> Result<(), Failure> {
    let first: &ManagedProtectedCatalogueReport = pair.first();
    if !matches!(trial, Trial::Return(_)) {
        assert!(pair.second().is_none() && first.operator_members().is_none());
        check_epoch_prefix(saved, current, 0);
        let (kind, refusal): (ProtectedAgreementKind, ProtectedHistoryError) = match trial {
            Trial::Short => (
                ProtectedAgreementKind::InsufficientGroups,
                ProtectedHistoryError::Core(time_core::FixtureConditionedError::Quorum(
                    time_core::QuorumError::InsufficientWorkingGroups,
                )),
            ),
            Trial::Withdraw | Trial::ShortWithdraw => (
                ProtectedAgreementKind::AvailabilityUnknown,
                ProtectedHistoryError::MappingWithdrawn,
            ),
            _ => (
                ProtectedAgreementKind::AvailabilityUnknown,
                ProtectedHistoryError::Policy(SourcePolicyError::Stale),
            ),
        };
        assert_quorum(first, Some((q, kind)));
        assert_eq!(first.operator_decision(), Some(Err(refusal)));
        return Ok(());
    }
    check_population(first, positions, q, Some(0))?;
    let returned: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    check_pass_jobs(returned, positions, PassTrial::Complete, 5, None, None)?;
    check_fresh_jobs(first, returned)?;
    assert_quorum(returned, Some((q, ProtectedAgreementKind::Witnessed)));
    check_epoch_prefix(saved, current, 5);
    assert_eq!(current[0].association.get(), saved[0].association.get() + 2);
    let decision: crate::ProtectedOperatorObservation = returned
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert_eq!(decision.comparison().threshold().working(), 5);
    assert_eq!(decision.comparison().maximum_depth(), 4);
    Ok(())
}

/// An expired first row cannot erase the last live contributor at its inclusive end.
/// # Errors
/// Propagate the controlled acquisition and comparison setup failures.
/// # Panics
/// Fail if the boundary, owner or final disposition changes.
#[test]
fn history_worker_keeps_last_live_contributor() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static CLAIMS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    exercise(Trial::Before, &SLOTS[0], &CLAIMS[0])?;
    exercise(Trial::Equal, &SLOTS[1], &CLAIMS[1])
}

/// The first permissible send supports three agreeing groups out of four and a fresh reissue.
/// # Errors
/// Propagate the controlled acquisition and comparison setup failures.
/// # Panics
/// Fail if the boundary, owner or final disposition changes.
#[test]
fn history_worker_excludes_only_fully_expired_fit() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static CLAIMS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    exercise(Trial::Return(3), &SLOTS[0], &CLAIMS[0])?;
    exercise(Trial::Return(4), &SLOTS[1], &CLAIMS[1])
}

/// Original withdrawal vetoes even a nonvoting position before the next pass.
/// # Errors
/// Propagate the controlled acquisition and comparison setup failures.
/// # Panics
/// Fail if the boundary, owner or final disposition changes.
#[test]
fn history_worker_rejects_withdrawn_absence_after_expiry() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    exercise(Trial::Withdraw, &SLOTS, &CLAIMS)
}

/// Neither an equal-valued clock allocation nor a new mapping revision
/// on the same clock can establish expiry on the retained chart.
/// # Errors
/// Propagate the controlled acquisition and comparison setup failures.
/// # Panics
/// Fail if the boundary, owner or final disposition changes.
#[test]
fn history_worker_requires_original_clock_for_expired_fit() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static CLAIMS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    exercise(Trial::OtherClock, &SLOTS[0], &CLAIMS[0])?;
    exercise(Trial::OtherRevision, &SLOTS[1], &CLAIMS[1])
}

/// Quorum shortage cannot mask loss of the original absence issuer.
/// # Errors
/// Propagate the controlled acquisition and comparison setup failures.
/// # Panics
/// Fail if the boundary, owner or final disposition changes.
#[test]
fn history_worker_rechecks_expired_absence_on_shortage() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static CLAIMS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    exercise(Trial::Short, &SLOTS[0], &CLAIMS[0])?;
    exercise(Trial::ShortWithdraw, &SLOTS[1], &CLAIMS[1])
}

/// Old measured history at every slot cannot establish a current clock.
/// # Errors
/// Propagate controlled worker failures.
/// # Panics
/// All new absences must be admitted locally without enabling comparison.
#[test]
fn history_worker_requires_measured_anchor_after_expiry() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    exercise(Trial::NoAnchor, &SLOTS, &CLAIMS)
}

/// An ordered support pass can lose a vote after the original triplet expires.
/// # Errors
/// Preserve incomplete job, observation or lease setup failures.
/// # Panics
/// Check each of the six decisions and the retained nonvoting fit.
#[test]
fn history_worker_rechecks_expiry_on_support_replacement() -> Result<(), Failure> {
    use super::super::run_working_support;
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    run_working_support(
        SupportRenewal::ExpiredReplacement,
        OpeningRequest::Support(time_core::FixtureOperatorFaultBudget::OneFault),
        (&SLOT, &CLAIM),
    )
}

/// An independent history, the charges just before and just after the
/// gap, and each actual slot population as projection begins. The old
/// numerical owner must stay intact until a new measurement replaces it.
pub(in super::super) struct ExpiredFit {
    stamp: MissingStamp,
    through: Instant,
    prior: Vec<PassEpoch>,
    peer: SocketAddr,
    before: SourcePolicySnapshot,
    paid: Option<SourcePolicySnapshot>,
    samples: Vec<Vec<PassEpoch>>,
}

impl ExpiredFit {
    /// Commit a complete measured catalogue on the worker lent by the
    /// renewal trial. Retire that subscription before the ordered plan.
    /// # Errors
    /// Reject an incomplete history, unavailable authority or timing bound.
    /// # Panics
    /// Require all five jobs, an idle slot and the old terminal cutoff.
    fn collect(
        worker: &PassWorker<ManagedWorker>,
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        clock: &Arc<HistoryClock>,
        position: usize,
    ) -> Result<Self, Failure> {
        let start: Instant = Instant::now();
        let cutoff: Instant = start
            .checked_add(super::super::super::WAIT)
            .ok_or(Failure::Deadline)?;
        let leases: Vec<Option<HistoryMappingLease>> =
            pass_leases(positions, clock, start..cutoff, PassTrial::Complete)?;
        let owners: Vec<Arc<HistoryMappingOwner>> = issuers(&leases);
        let probe: PassProbe<'_> = PassProbe::new(
            authority,
            positions,
            &owners,
            PassTrial::Complete,
            PassDecision::CollectionOnly,
            cutoff,
        );
        let mut projected: bool = false;
        let mut prepared: bool = false;
        let (pair, jobs): (ManagedProtectedCataloguePairReport, usize) = probe.run_on(
            worker.lend(),
            None,
            leases,
            None,
            &mut |_: CatalogueRead| -> Instant {
                projected = true;
                Instant::now()
            },
            &mut |_: Option<&time_core::FixtureConditionedCombination>,
                  _: Option<&time_core::FixtureOperatorSupport>|
             -> () {
                prepared = true;
            },
        )?;
        let warm: &ManagedProtectedCatalogueReport = pair.first();
        assert!(!projected && !prepared);
        check_pass_jobs(warm, positions, PassTrial::Complete, jobs, None, None)?;
        assert!(warm.operator_decision().is_none() && pair.second().is_none());
        assert_eq!(worker.slot.sealed_count(), Ok(0));
        assert!(probe.observer.get().is_some_and(
            |target: &Arc<super::super::PowerTarget>| -> bool { target.prepare().is_ok() }
        ));
        assert!(
            owners
                .iter()
                .all(|owner: &Arc<HistoryMappingOwner>| -> bool {
                    !owner.gate_is_held() && Arc::strong_count(owner) == 1
                })
        );
        let prior: Vec<PassEpoch> = pass_epochs(authority, positions)?;
        for (original, stored) in warm.series().iter().zip(&prior) {
            check_series_evidence(original, stored)?;
        }
        let through: Instant =
            super::last_cutoff(&warm.series()[position], &prior[position], authority)?;
        let send: Instant = through
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        let stamp: MissingStamp = MissingStamp::Retained {
            position,
            send,
            expected: Ok(()),
        };
        let peer: SocketAddr = warm.series()[position]
            .first()
            .ok_or(Failure::Control)?
            .peer_endpoint();
        let before: SourcePolicySnapshot = authority
            .source(position)
            .map_err(Failure::SourcePolicy)?
            .policy_snapshot(peer)
            .map_err(Failure::SourcePolicy)?;
        approach_cutoff(through)?;
        Ok(Self {
            stamp,
            through,
            prior,
            peer,
            before,
            paid: None,
            samples: Vec::new(),
        })
    }

    /// Return the prescribed job and send instant without reading its outcome.
    pub(in super::super) const fn stamp(&self) -> MissingStamp {
        self.stamp
    }

    /// Capture the actual slot owners before any comparison guards. Check
    /// the original missing member before it can be replaced by another job.
    /// # Errors
    /// Reject missing evidence, an unreadable position or an absent policy.
    /// # Panics
    /// Require exact order and unchanged stored values outside the prefix.
    pub(in super::super) fn observe(
        &mut self,
        probe: &PassProbe<'_>,
        replaced: usize,
    ) -> Result<(), Failure> {
        let position: usize = self.stamp.position();
        assert_eq!(self.samples.len(), replaced);
        let current: Vec<PassEpoch> = pass_epochs(probe.authority, probe.positions)?;
        if let Some(first) = self.samples.first() {
            check_epoch_prefix(first, &current, replaced);
        } else {
            let source: SourceHandle = probe
                .authority
                .source(position)
                .map_err(Failure::SourcePolicy)?;
            self.paid = Some(
                source
                    .policy_snapshot(self.peer)
                    .map_err(Failure::SourcePolicy)?,
            );
        }
        if replaced <= position {
            check_same_epoch(&self.prior[position], &current[position]);
            let slot: std::sync::MutexGuard<'_, crate::nts_ke_experiment::SourceHistory> = probe
                .authority
                .history_slot(&probe.positions[position])
                .map_err(Failure::SourcePolicy)?;
            assert!(
                slot.floor()
                    .is_some_and(|at: Instant| -> bool { at > self.through })
            );
            assert_eq!(slot.next_invocation(), std::num::NonZeroU64::new(3));
        }
        self.samples.push(current);
        Ok(())
    }

    /// Compare each newly learned row to its own actual worker receipt.
    /// An unchanged principal cannot emit twice without a new observation.
    /// # Errors
    /// Preserve a missing projection, sample or emission.
    /// # Panics
    /// Require exactly one first issue on return and no replayed credit.
    fn check_credit(
        &self,
        probe: &PassProbe<'_>,
        pair: &ManagedProtectedCataloguePairReport,
    ) -> Result<(), Failure> {
        let restored: usize = self.stamp.position() + 1;
        let mut issued: [Option<std::num::NonZeroU64>; 5] = [None; 5];
        let mut last_round: Option<std::num::NonZeroU64> = None;
        assert_eq!(self.samples.len(), 6);
        for (replaced, rows) in self.samples.iter().enumerate().skip(restored) {
            let observed: crate::ProtectedOperatorObservation = if replaced == 5 {
                pair.second()
                    .and_then(ManagedProtectedCatalogueReport::operator_decision)
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?
            } else {
                *pair
                    .intermediate_decision(replaced)
                    .ok_or(Failure::Control)?
            };
            let update: &time_core::FixtureReferenceUpdate =
                observed.reference_update().ok_or(Failure::Control)?;
            let principal: usize = update.principal_position().ok_or(Failure::Control)?;
            let epoch: &PassEpoch = rows.get(principal).ok_or(Failure::Control)?;
            let at: time_domain::MonotonicNs = probe
                .authority
                .history_slot(&probe.positions[principal])
                .map_err(Failure::SourcePolicy)?
                .comparison_time(observed.projected_at())
                .map_err(|_| Failure::Deadline)?;
            super::assert_coordinate(at, observed.projection_coordinate());
            let sample: RateSample = RateSample {
                at,
                received: epoch.timing[2].0,
                row: epoch.rows[2],
            };
            let earned: bool =
                issued[principal].replace(epoch.association) != Some(epoch.association);
            let round: std::num::NonZeroU64 = u64::try_from(replaced + 1)
                .ok()
                .and_then(std::num::NonZeroU64::new)
                .ok_or(Failure::Control)?;
            forecast::check_emission(
                &observed,
                round,
                earned.then_some(&sample),
                probe.expected_clock,
            )?;
            assert_eq!(update.estimate().is_some(), earned);
            if earned {
                last_round = Some(round);
            }
            let model: &time_core::FixtureConditionedFrequency =
                observed.frequency().ok_or(Failure::Control)?;
            assert_eq!(
                model.closing_forecast().map(
                    |forecast: time_core::FixtureConditionedForecast| -> std::num::NonZeroU64 {
                        forecast.emitted_round()
                    }
                ),
                last_round
            );
        }
        Ok(())
    }

    /// Check the gap and debit on both paths. Only the renewed path may
    /// replace the expired association and earn a reference.
    /// # Errors
    /// Propagate incomplete history, receipt or policy evidence.
    /// # Panics
    /// Refuse any debit loss, extra invocation, early issue or stale update.
    pub(in super::super) fn check(
        &self,
        probe: &PassProbe<'_>,
        pair: &ManagedProtectedCataloguePairReport,
        case: SupportRenewal,
    ) -> Result<(), Failure> {
        let MissingStamp::Retained { position, send, .. } = self.stamp else {
            return Err(Failure::Control);
        };
        assert_eq!(case.position(), position);
        let opening: &crate::ManagedProtectedSeriesReport = &pair.first().series()[position];
        let first: &ManagedProtectedReceipt = opening.first().ok_or(Failure::Control)?;
        assert_eq!(first.application_clock_captures()[0].monotonic(), send);
        assert!(first.application_clock_captures()[0].monotonic_after() > self.through);
        assert_eq!(opening.unmeasured_admission(), Some(Ok(())));
        let debit: &SourcePolicySnapshot = self.paid.as_ref().ok_or(Failure::Control)?;
        super::check_charges(opening, &self.before, debit)?;
        let current: Vec<PassEpoch> = pass_epochs(probe.authority, probe.positions)?;
        check_epoch_prefix(self.samples.last().ok_or(Failure::Control)?, &current, 0);
        let after: SourcePolicySnapshot = probe
            .authority
            .source(position)
            .map_err(Failure::SourcePolicy)?
            .policy_snapshot(self.peer)
            .map_err(Failure::SourcePolicy)?;
        if case == SupportRenewal::WithdrawAbsence {
            assert_eq!(self.samples.len(), 2);
            check_same_epoch(&self.prior[position], &current[position]);
            return super::check_charges(opening, &self.before, &after);
        }
        let renewal: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
        super::check_charges(&renewal.series()[position], debit, &after)?;
        assert_eq!(
            current[position].association.get(),
            self.prior[position].association.get() + 2
        );
        self.check_credit(probe, pair)
    }
}

/// Borrow the same worker for the old collection and consume it for
/// the gap and ordered replacements. Each starts its own subscription.
/// # Errors
/// Preserve failed warmup or inspection.
/// # Panics
/// Require no outstanding slot after normal or interrupted return.
fn scored_return(
    case: SupportRenewal,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55, 66])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let worker: PassWorker<ManagedWorker> = PassWorker::new(owners);
    let history: ExpiredFit =
        ExpiredFit::collect(&worker, &authority, &positions, &clock, case.position())?;
    let request: OpeningRequest = OpeningRequest::Ranked(PassCalculation::Supported(
        time_core::FixtureOperatorFaultBudget::OneFault,
    ));
    run_renewal(
        case,
        request,
        &authority,
        &positions,
        &clock,
        worker,
        Some(history),
    )?;
    assert_eq!(owners.0.sealed_count(), Ok(0));
    Ok(())
}

/// Reference scores require a measured replacement even after expiry.
/// # Errors
/// Preserve incomplete job, observation or lease setup failures.
/// # Panics
/// Require the original three decisions and no fourth preparation for a
/// missing replacement. After a missing opening, require fresh credit
/// only at its actual replacement, or none after earlier withdrawal.
#[test]
fn history_worker_demands_measured_scored_replacement() -> Result<(), Failure> {
    use super::super::run_working_support;
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    run_working_support(
        SupportRenewal::ExpiredScoredReplacement,
        OpeningRequest::Ranked(PassCalculation::Supported(
            time_core::FixtureOperatorFaultBudget::OneFault,
        )),
        (&SLOTS[0], &CLAIMS[0]),
    )?;
    scored_return(SupportRenewal::LearnOnReturn, (&SLOTS[1], &CLAIMS[1]))?;
    scored_return(SupportRenewal::FirstGap, (&SLOTS[2], &CLAIMS[2]))?;
    scored_return(SupportRenewal::WithdrawAbsence, (&SLOTS[3], &CLAIMS[3]))
}
