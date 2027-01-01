// SPDX-License-Identifier: GPL-2.0-only
//! Grouped delay refusal and explicit fresh recovery. Only the original
//! worker is lent across calls. Every call owns a new chart and observer.

use std::cell::Cell;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use time_core::{FixtureConditionedError, FixtureOperatorFaultBudget, FixturePositionRole};

use super::super::super::Observation;
use super::super::{
    Case, Config, Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner, ManagedWorker,
    PassBoundary, PassCalculation, PassDecision, PassEpoch, PassReplies, PassTrial, PowerTarget,
    ProcessAdmission, ProtectedRequests, SourceConfigurationSnapshot, SourcePolicyAuthority,
    SourcePolicyError, SubmissionReservation, SubmitError, SubmittedJob, WorkerSlot, assert_quorum,
    check_epoch_prefix, check_fresh_jobs, check_operator_members, operator_catalogue,
    pass_captures, pass_epochs, submit_pass_member,
};
use super::{ExcessPeerDelay, ORDINARY, RAISED, Replies, check_report, declare, history_clock};
use crate::nts_ke_experiment::managed_preview::{
    CatalogueComparison, CatalogueInputs, CataloguePasses, CatalogueRead,
};
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ProtectedAgreementKind,
    ProtectedHistoryComparison, ProtectedHistoryError, ProtectedOperatorObservation,
    SourcePolicySnapshot,
};

const GROUPS: usize = 4;
const SERIES: PassTrial = PassTrial::Ranked {
    preferred: 0,
    end: None,
    calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::OneFault),
};

/// One original set of policy, provider and mapping owners across acquisitions.
struct Session {
    /// Keep native coordinates advancing across repeated calls on this path.
    captured: Cell<usize>,
    authority: SourcePolicyAuthority,
    positions: Vec<SourceConfigurationSnapshot>,
    issuers: Vec<Arc<HistoryMappingOwner>>,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    worker: ManagedWorker,
    witness: Arc<OnceLock<Weak<()>>>,
}

/// Keep the quorum and combination request independent of availability.
/// # Errors
/// Refuse a malformed or absent controlled request.
fn request() -> Result<CatalogueComparison, Failure> {
    PassDecision::Compare(3)
        .request(SERIES)?
        .ok_or(Failure::Control)
}

impl Session {
    /// Observe both policy writers for the selected loopback endpoint.
    /// # Errors
    /// Refuse an unknown position or unavailable snapshot.
    fn charges(&self, index: usize) -> Result<SourcePolicySnapshot, Failure> {
        let address: u8 = u8::try_from(index + 1).map_err(|_| Failure::Control)?;
        let peer: SocketAddr = SocketAddr::from(([127, 0, 0, address], 123));
        self.authority
            .source(index)
            .and_then(|source: crate::SourceHandle| source.policy_snapshot(peer))
            .map_err(Failure::SourcePolicy)
    }

    /// Acquire one healthy pass or deteriorate a single peer in the second.
    /// # Errors
    /// Preserve setup, observer, transport, original history and job failures.
    /// # Panics
    /// Require an actual submission and fresh observer per call. Inspect the
    /// first complete set before replacement. A refused update cannot close.
    fn acquire(
        &self,
        passes: CataloguePasses,
        delayed: Option<usize>,
    ) -> Result<(ManagedProtectedCataloguePairReport, Vec<PassEpoch>), Failure> {
        let cutoff: Instant = Instant::now()
            .checked_add(super::super::super::WAIT)
            .ok_or(Failure::Deadline)?;
        let wall: SystemTime = UNIX_EPOCH
            .checked_add(Duration::from_secs(2_946_094_823))
            .ok_or(Failure::Deadline)?;
        let sent: Cell<usize> = Cell::new(0);
        let registered: Cell<bool> = Cell::new(false);
        let closed: Cell<bool> = Cell::new(false);
        let mut before: Option<SourcePolicySnapshot> = None;
        let mut first: Result<Vec<PassEpoch>, Failure> = Err(Failure::Control);
        let mut edges: Vec<CatalogueRead> = Vec::new();
        let pair: ManagedProtectedCataloguePairReport = self
            .authority
            .invoke_catalogue_for_test(
                (&self.positions, cutoff, Some(request()?), passes),
                || -> &ManagedWorker { &self.worker },
                |_: Arc<PowerTarget>| {
                    assert!(!registered.replace(true));
                    assert_eq!(self.slot.observer().poll_until(cutoff), Observation::Busy);
                    Ok(|| -> Result<(), NonZeroU32> {
                        assert!(!closed.replace(true));
                        assert_eq!(self.slot.observer().poll_until(cutoff), Observation::Taken);
                        assert_eq!(self.witness.get().map(Weak::strong_count), Some(1));
                        Ok(())
                    })
                },
                |reservation: SubmissionReservation,
                 selection: ProtectedRequests|
                 -> Result<SubmittedJob, SubmitError> {
                    assert!(registered.get() && !closed.get());
                    assert!(matches!(selection, ProtectedRequests::History));
                    let total: usize = sent.get();
                    let index: usize = total % GROUPS;
                    let terminal: &'static Replies = if total >= GROUPS && delayed == Some(index) {
                        assert!(before.is_none());
                        before = Some(self.charges(index).map_err(|_| SubmitError::Control)?);
                        &RAISED
                    } else {
                        &ORDINARY
                    };
                    sent.set(total + 1);
                    submit_pass_member(
                        reservation,
                        selection,
                        (self.admission, Arc::clone(&self.witness)),
                        self.authority
                            .source(index)
                            .map_err(|_| SubmitError::Control)?,
                        (index, SERIES, PassReplies::Screened(terminal)),
                        (Case::NewestAdvertised, Some(wall)),
                        cutoff,
                    )
                },
                &mut CatalogueInputs {
                    prepare: &mut |index: usize, _: &mut Config| {
                        assert_eq!(index, sent.get() % GROUPS);
                        let original: Option<HistoryMappingLease> = self.issuers[index].lease();
                        assert!(original.is_some());
                        original
                    },
                    capture: &|context, outcome| {
                        let next: usize = self.captured.get() + 1;
                        self.captured.set(next);
                        pass_captures(context, outcome, next, PassBoundary::Ordered)
                    },
                    read: Some(&mut |edge: CatalogueRead| -> Instant {
                        if edges.is_empty() {
                            assert_eq!(sent.get(), GROUPS);
                            first = pass_epochs(&self.authority, &self.positions);
                        }
                        edges.push(edge);
                        Instant::now()
                    }),
                    before_close: None,
                    after_reference: None,
                    transpose_absence: None,
                    continuation: None,
                },
            )
            .map_err(|_| Failure::Control)?;
        assert!(registered.get() && closed.get());
        assert_eq!(self.slot.sealed_count(), Ok(0));
        let prior: Vec<PassEpoch> = first?;
        self.check_passes(&pair, passes, delayed, before, sent.get(), &edges)?;
        Ok((pair, prior))
    }

    /// Count the actual jobs, acquisitions and successful comparisons in order.
    /// # Errors
    /// Fail on lost original charges, reports or intermediate decisions.
    /// # Panics
    /// Only the accepted prefix may reach the final clock read.
    fn check_passes(
        &self,
        pair: &ManagedProtectedCataloguePairReport,
        passes: CataloguePasses,
        delayed: Option<usize>,
        before: Option<SourcePolicySnapshot>,
        sent: usize,
        edges: &[CatalogueRead],
    ) -> Result<(), Failure> {
        use CatalogueRead::{Closing, Projection};
        let initial: &ManagedProtectedCatalogueReport = pair.first();
        assert_eq!(initial.power_unregistration_error(), None);
        assert!(initial.interruption().is_none() && initial.idle_interruption().is_none());
        assert_eq!(initial.operator_decision().and_then(Result::err), None);
        assert_quorum(initial, Some((3, ProtectedAgreementKind::Witnessed)));
        let estimate: &time_core::FixtureConditionedCombination =
            initial.combined_estimate().ok_or(Failure::Control)?;
        let support: time_core::FixtureOperatorSupport =
            estimate.operator_support().ok_or(Failure::Control)?;
        assert_eq!(support.budget(), FixtureOperatorFaultBudget::OneFault);
        assert_eq!(usize::from(support.working()), GROUPS);
        assert!(support.bounds_q33().is_some());
        assert!(estimate.maximum_displacement_q33().is_some());
        check_operator_members(
            initial,
            &self.positions,
            &[FixturePositionRole::OuterSupporter; GROUPS],
        )?;
        let mut expected: Vec<CatalogueRead> = vec![Projection, Closing];
        if let Some(index) = delayed {
            let failed: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
            assert_eq!(sent, GROUPS + index + 1);
            assert_eq!(failed.series().len(), index + 1);
            assert_eq!(failed.population(), GROUPS);
            assert_eq!(failed.power_unregistration_error(), None);
            assert!(failed.interruption().is_none() && failed.idle_interruption().is_none());
            check_fresh_jobs(initial, failed)?;
            check_report(
                &failed.series()[index],
                Err(ExcessPeerDelay),
                &before.ok_or(Failure::Control)?,
                &self.charges(index)?,
            )?;
            if matches!(passes, CataloguePasses::Refresh) {
                for replaced in 1..=index {
                    expected.extend([Projection, Closing]);
                    let observation: &ProtectedOperatorObservation = pair
                        .intermediate_decision(replaced)
                        .ok_or(Failure::Control)?;
                    assert_eq!(
                        usize::from(observation.comparison().threshold().working()),
                        GROUPS
                    );
                    assert_eq!(
                        observation
                            .reference_update()
                            .and_then(time_core::FixtureReferenceUpdate::updated_position),
                        Some(replaced - 1)
                    );
                }
            }
            assert!(pair.intermediate_decision(index + 1).is_none());
            expected.push(Projection);
        } else {
            assert_eq!(sent, GROUPS);
            assert!(pair.second().is_none() && before.is_none());
        }
        assert_eq!(edges, expected);
        Ok(())
    }

    /// Keep the old slot usable as history only. Explicit comparisons
    /// must still require the complete, admitted originals of this pass.
    /// # Errors
    /// Refuse missing reports or an unavailable historical comparison.
    /// # Panics
    /// No inferred absence, reduced quorum or fresh calculation is permitted.
    fn refusal(&self, failed: &ManagedProtectedCatalogueReport) -> Result<(), Failure> {
        let comparison: CatalogueComparison = request()?;
        let now: Instant = Instant::now();
        let historical: ProtectedHistoryComparison = self
            .authority
            .compare_protected_history(now, comparison.horizon, comparison.quorum)
            .map_err(|_| Failure::Control)?;
        assert!(historical.has_common_tick());
        assert_eq!(historical.maximum_depth(), GROUPS);
        let refusal: SourcePolicyError = if failed.series().len() == GROUPS {
            SourcePolicyError::Stale
        } else {
            SourcePolicyError::InvalidSelection
        };
        for compared in [
            failed.compare_at(&self.authority, now, comparison.horizon, comparison.quorum),
            failed.compare_operators_at(
                &self.authority,
                now,
                comparison.horizon,
                comparison.quorum,
            ),
        ] {
            assert_eq!(compared, Err(ProtectedHistoryError::Policy(refusal)));
        }
        assert_quorum(
            failed,
            Some((3, ProtectedAgreementKind::AvailabilityUnknown)),
        );
        assert!(failed.initial_principal().is_none() && failed.operator_members().is_none());
        assert!(failed.combined_estimate().is_none());
        assert_eq!(
            failed.operator_decision().and_then(Result::err),
            Some(ProtectedHistoryError::Core(
                FixtureConditionedError::ExcessDelay
            ))
        );
        Ok(())
    }
}

/// Keep one worker, one provider and the original path declarations. Warm six
/// rows per path, then refuse the terminal delay before explicit recovery.
/// # Errors
/// Preserve setup, job, timing and comparison failures.
/// # Panics
/// Each successful replacement advances just its own position. A failed
/// series never advances the fit and cannot grant another automatic pass.
fn exercise(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    passes: CataloguePasses,
    delayed: usize,
) -> Result<(), Failure> {
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33, 55])?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let mut issuers: Vec<Arc<HistoryMappingOwner>> = Vec::new();
    for position in &positions {
        issuers.push(Arc::new(declare(position, &clock, 17, true)?));
    }
    let witness: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let session: Session = Session {
        captured: Cell::new(0),
        authority,
        positions,
        issuers,
        slot,
        admission,
        worker: ManagedWorker::new(slot),
        witness: Arc::clone(&witness),
    };
    let (_, warm): (ManagedProtectedCataloguePairReport, Vec<PassEpoch>) =
        session.acquire(CataloguePasses::One, None)?;
    let (pair, prior): (ManagedProtectedCataloguePairReport, Vec<PassEpoch>) =
        session.acquire(passes, Some(delayed))?;
    check_epoch_prefix(&warm, &prior, GROUPS);
    let failed: &ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let retained: Vec<PassEpoch> = pass_epochs(&session.authority, &session.positions)?;
    check_epoch_prefix(&prior, &retained, delayed);
    session.refusal(failed)?;

    let (fresh, recovered): (ManagedProtectedCataloguePairReport, Vec<PassEpoch>) =
        session.acquire(CataloguePasses::One, None)?;
    check_epoch_prefix(&retained, &recovered, GROUPS);
    assert_eq!(
        recovered[delayed].association.get(),
        prior[delayed].association.get() + 2
    );
    let old: &crate::ManagedProtectedReceipt =
        failed.series()[delayed].first().ok_or(Failure::Control)?;
    let new: &crate::ManagedProtectedReceipt = fresh.first().series()[delayed]
        .first()
        .ok_or(Failure::Control)?;
    assert!(!new.same_invocation(old) && !new.same_ke_association(old) && !new.same_exchange(old));
    session.refusal(failed)?;
    drop(session);
    assert_eq!(witness.get().map(Weak::strong_count), Some(0));
    Ok(())
}

/// A full second pass cannot substitute the older fourth fit.
/// # Errors
/// Keep the original controlled acquisition failures.
#[test]
fn history_worker_refuses_delayed_catalogue_member() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    exercise(&SLOT, &ADMISSION, CataloguePasses::Pair, 3)
}

/// A rolling replacement stops after its first successful update.
/// # Errors
/// Keep the original controlled acquisition failures.
#[test]
fn history_worker_stops_scored_renewal_on_delay() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    exercise(&SLOT, &ADMISSION, CataloguePasses::Refresh, 1)
}
