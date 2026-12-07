// SPDX-License-Identifier: GPL-2.0-only
//! Controlled supplier cases through the real managed join and historical report.

use std::num::NonZeroU64;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};

use super::{
    Failure, Hooks, LoopbackSuccessor, PairConfigurations, PairLoopbackPeer, PairPeerJoin,
    ProcessAdmission, WorkerSlot, assert_pair_loopback_report_with_nak, pair_loopback_authority,
    pair_loopback_config, pair_loopback_peer, pair_loopback_peers, poison_joined_receiving_stop,
    spawn_pair_loopback_peer_with_nak, submit_pair_loopback,
};
use crate::nts_ke_experiment::datagram::{
    ManagedProtectedHistory, ProtectedHistory, ReceivedInvocation, receive_joined,
    tests::LoopbackPeerLeg,
};
use crate::nts_ke_experiment::job::{
    JoinedOutcome, ManagedWorker, PreparedInvocation, ReceivingOutcome, Termination,
};
use crate::nts_ke_experiment::power_target::PowerTarget;
use crate::nts_ke_experiment::profile::FullAuthenticationBracket;
use crate::nts_ke_experiment::receiving::{
    FixtureMapping, FixtureMappingOwner, ManagedReceivingContext,
};
use crate::nts_ke_experiment::{
    Config, InvocationCompletion, ManagedObservedJob, ManagedSuccessorEffect,
    ManagedSuccessorTerminal, RunFailed, StopHandle, finish_observing, prepare_managed_observed,
};
use crate::{
    ManagedProtectedReceipt, ManagedProtectedReport, ManagedProtectedTerminal,
    ProtectedReceiptAdmission, SoftwareClock, SourceConfigurationSnapshot, SourcePolicyAuthority,
};

/// Select an observation after actual worker join, before either receipt transfers.
enum ReceivingGateControl {
    /// Retain the exact prepared Stop owner for read-only probes during receiving.
    Observe(Arc<OnceLock<StopHandle>>),
    /// Make both original gates unavailable to distinguish acquisition precedence.
    StopBeforePolicy(Arc<OnceLock<StopHandle>>),
}

/// The fixture independently selects a bounded uncertainty allowance.
const UNCERTAINTY_LIMIT: Duration = Duration::from_nanos(20);
/// Long enough for one or two jobs in the original loopback fixture.
const WINDOW: Duration = Duration::from_secs(10);

/// Inputs borrowed or owned by one actual worker dispatch and joined take.
struct ReceivingCase<'a> {
    /// Original managed worker and provider across permitted reissues.
    worker: &'a ManagedWorker,
    /// Actual live power binding until after the receiving decision.
    power: &'a PowerTarget,
    /// Original independent authenticated exchange peer.
    peer: &'a PairLoopbackPeer,
    /// Whether the peer sends one correlated NTS NAK before its ordinary terminal.
    sends_nak: bool,
    /// Current controlled mapping issuer whose revision is bound before submission.
    mapping: &'a Arc<FixtureMappingOwner>,
    /// Exclusive cutoff shared by the peer and the actual prepared job.
    cutoff: Instant,
    /// Optional controlled monotonic coordinate for the guarded final sample.
    receiving_at: Option<Instant>,
    /// Select another genuine prepared invocation for the identity control.
    foreign_context: Option<ManagedReceivingContext>,
    /// Optional change delivered after packet commit, before worker retirement.
    hooks: Hooks,
    /// Optional control at the actual joined consumer, after acquisition completes.
    gate_control: Option<ReceivingGateControl>,
}

/// Immutable histories and charged work captured from the genuine joined producer.
/// Retaining these two detached allocations preserves no socket or receiving authority.
struct OriginalJoinedFacts {
    /// First and terminal ordinary commits, in their original order.
    histories: [Arc<ManagedProtectedHistory>; 2],
    /// Actual attempted sends, complete sends and unspent driver allowance.
    work: (usize, usize, usize),
    /// Original optional admitted recovery indication.
    first_nak_at: Option<Instant>,
    /// Original remaining checkout, frame and byte allowances.
    association_work: Option<(usize, usize, usize)>,
}

impl OriginalJoinedFacts {
    /// Observe only a normally retired genuine two-ordinary-receipt producer.
    /// # Errors
    /// Refuse absent, abnormal or differently shaped joined facts without taking custody.
    /// # Panics
    /// Fail if the terminal NAK projection disagrees with the retired driver's mark or chronology.
    fn capture(receiving: &ReceivingOutcome) -> Result<Self, Failure> {
        let joined: &JoinedOutcome = receiving.original_joined();
        if joined.termination != Termination::Returned || !joined.retired {
            return Err(Failure::Control);
        }
        let Some(Ok(InvocationCompletion::ManagedSuccessor(terminal))) = &joined.operation else {
            return Err(Failure::Control);
        };
        let ManagedSuccessorTerminal {
            result,
            first_nak_at,
            remaining_association_work,
        }: &ManagedSuccessorTerminal = terminal;
        let Ok(ManagedSuccessorEffect::Ordinary(last)) = result else {
            return Err(Failure::Control);
        };
        let first: &Arc<ManagedProtectedHistory> =
            joined.first_receipt().ok_or(Failure::Control)?;
        let driver_nak: Option<Instant> = joined.first_nak_at();
        assert_eq!(*first_nak_at, driver_nak);
        if let Some(nak_at) = driver_nak {
            assert!(first.history().committed_at() <= nak_at);
            assert!(nak_at <= last.history().received_at());
        }
        Ok(Self {
            histories: [Arc::clone(first), Arc::clone(last)],
            work: joined.datagram_work_snapshot().ok_or(Failure::Control)?,
            first_nak_at: *first_nak_at,
            association_work: *remaining_association_work,
        })
    }

    /// Check original immutable allocations after the actual joined receiving transfer.
    /// # Errors
    /// Refuse a missing or non-ordinary received history.
    /// # Panics
    /// Fail if receiving substitutes either original allocation, including opaque policy facts.
    fn assert_received(&self, received: &ReceivedInvocation) -> Result<(), Failure> {
        let ReceivedInvocation::ManagedSuccessor(received) = received else {
            return Err(Failure::Control);
        };
        let actual: [&ManagedProtectedHistory; 2] = [
            received.first_history().ok_or(Failure::Control)?,
            received.terminal_history().ok_or(Failure::Control)?,
        ];
        for (original, current) in self.histories.iter().zip(actual) {
            assert!(std::ptr::eq(Arc::as_ptr(original), current));
        }
        Ok(())
    }

    /// Compare the complete exposed original receipt facts and exact spent-work projection.
    /// # Errors
    /// Refuse a missing or non-ordinary report receipt.
    /// # Panics
    /// Fail if report projection changes an original field or refunds any charged work.
    fn assert_report(&self, report: &ManagedProtectedReport) -> Result<(), Failure> {
        let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
        let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
            return Err(Failure::Control);
        };
        for (original, current) in self.histories.iter().zip([first, last]) {
            assert_original_receipt(current, original);
        }
        assert_eq!(
            (
                report.attempted_sends(),
                report.fully_submitted_sends(),
                report.remaining_driver_work(),
            ),
            self.work,
        );
        assert_eq!(report.first_nak_at(), self.first_nak_at);
        assert_eq!(report.remaining_association_work(), self.association_work);
        Ok(())
    }
}

/// Compare every exposed stored receipt fact with its genuine pre-receiving history.
/// The separate allocation assertion preserves inaccessible immutable policy/identity facts;
/// this projection does not inspect secrets or claim whole live-owner state equality.
/// # Panics
/// Fail if report projection substitutes configuration, authentication, header or clock facts.
fn assert_original_receipt(current: &ManagedProtectedReceipt, original: &ManagedProtectedHistory) {
    let history: &ProtectedHistory = original.history();
    let header: ntp_wire::RawHeader = history.receipt().fields().header();
    assert!(
        current
            .configuration()
            .same_configuration(original.configuration())
    );
    assert_eq!(
        (current.local_endpoint(), current.peer_endpoint()),
        history.endpoints(),
    );
    assert_eq!(
        current.certificate_time_provenance(),
        history.certificate_time_provenance(),
    );
    assert_eq!(current.full_authentication_bracket(), None);
    assert_eq!(
        current.component_authentication_bracket(),
        history
            .full_authentication_bracket()
            .map(|bracket: FullAuthenticationBracket| bracket.bounds()),
    );
    assert_eq!(current.packet_bytes(), original.summary().packet_bytes);
    assert_eq!(
        current.initial_cookie_population(),
        (original.summary().cookies, original.summary().cookie_bytes),
    );
    assert_eq!(current.leap_indicator(), header.leap_indicator());
    assert_eq!(current.peer_stratum(), header.stratum());
    assert_eq!(current.peer_precision_exponent(), header.precision());
    assert_eq!(current.peer_root_delay_bits(), header.root_delay_bits());
    assert_eq!(
        current.peer_root_dispersion_bits(),
        header.root_dispersion_bits(),
    );
    assert_eq!(
        current.peer_timestamps(),
        [header.receive_timestamp(), header.transmit_timestamp()],
    );
    assert_eq!(current.committed_at(), history.committed_at());
    assert_eq!(current.received_at(), history.received_at());
    assert_eq!(
        current
            .application_clock_captures()
            .map(|clock: SoftwareClock| {
                (clock.monotonic(), clock.utc(), clock.monotonic_after())
            }),
        history.captures().map(|clock: SoftwareClock| {
            (clock.monotonic(), clock.utc(), clock.monotonic_after())
        }),
    );
    assert!(current.retains_run_context(history.run_context()));
    #[cfg(windows)]
    assert!(current.application_native_clock_captures() == history.native_captures());
    assert_eq!(
        current.application_wall_elapsed_bounds(),
        history.application_wall_elapsed_bounds(),
    );
}

/// Drive real original peer packets, worker retirement, joined take and report.
/// Return the report with original joined facts for later historical comparisons.
/// # Errors
/// Preserve the actual source, preparation, peer or receiving fixture failure.
/// # Panics
/// Fail if receiving or reporting changes original facts, custody or charged work.
fn receive_originals(
    authority: &SourcePolicyAuthority,
    admission: &'static ProcessAdmission,
    case: ReceivingCase<'_>,
) -> Result<(ManagedProtectedReport, OriginalJoinedFacts), Failure> {
    let ReceivingCase {
        worker,
        power,
        peer,
        sends_nak,
        mapping,
        cutoff,
        receiving_at,
        foreign_context,
        hooks,
        gate_control,
    }: ReceivingCase<'_> = case;
    let config: Config = pair_loopback_config(authority, &peer.expected)?;
    let ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    }: ManagedObservedJob<'_> = prepare_managed_observed(config, Some(cutoff), worker, power)
        .map_err(|_| Failure::Control)?;
    let receiving: ManagedReceivingContext = foreign_context
        .unwrap_or(receiving)
        .with_fixture_mapping(mapping);
    let receiving: ManagedReceivingContext = match receiving_at {
        Some(now) => receiving.with_observed_at(now),
        None => receiving,
    };
    std::thread::scope(|scope| {
        let peer_job: PairPeerJoin<'_> = spawn_pair_loopback_peer_with_nak(
            scope,
            &peer.socket,
            LoopbackSuccessor::ApplyOrdinary,
            sends_nak,
        )?;
        let submit = || {
            submit_pair_loopback(
                reservation,
                admission,
                Arc::new(OnceLock::<Weak<()>>::new()),
                cutoff,
                peer.remote,
                hooks,
            )
        };
        let mut originals: Option<OriginalJoinedFacts> = None;
        let result: Result<ReceivedInvocation, RunFailed> = (|| {
            let joined: ReceivingOutcome = submit()
                .map_err(RunFailed::Submission)?
                .receive()
                .map_err(RunFailed::Collection)?;
            let facts: OriginalJoinedFacts = OriginalJoinedFacts::capture(&joined)
                .map_err(|failure: Failure| RunFailed::Operation(failure.into()))?;
            let received: ReceivedInvocation = match gate_control {
                Some(control) => {
                    receive_with_gate_control(joined, &receiving, &stop, authority, peer, control)
                }
                None => receive_joined(
                    joined,
                    None,
                    Some(&receiving),
                    #[cfg(windows)]
                    || None,
                ),
            }?;
            facts
                .assert_received(&received)
                .map_err(|failure: Failure| RunFailed::Operation(failure.into()))?;
            originals = Some(facts);
            Ok(received)
        })();
        let report: ManagedProtectedReport = ManagedProtectedReport::from_observed(Ok(
            finish_observing(result, &stop, Some(active), || Ok(())),
        ))
        .map_err(|_| Failure::Control)?;
        let peer_history: [LoopbackPeerLeg<Instant>; 2] =
            peer_job.join().map_err(|_| Failure::Control)??;
        assert_pair_loopback_report_with_nak(
            &report,
            &peer.expected,
            cutoff,
            peer_history,
            sends_nak,
        )?;
        let originals: OriginalJoinedFacts = originals.ok_or(Failure::Control)?;
        originals.assert_report(&report)?;
        Ok((report, originals))
    })
}

/// Apply outside contention only after genuine join, then consume both originals.
/// # Errors
/// Preserve original source custody, Stop poisoning and joined consumer failures.
/// # Panics
/// Fail if the prepared Stop owner changes or receiving alters retained policy records.
fn receive_with_gate_control(
    joined: ReceivingOutcome,
    receiving: &ManagedReceivingContext,
    stop: &StopHandle,
    authority: &SourcePolicyAuthority,
    peer: &PairLoopbackPeer,
    control: ReceivingGateControl,
) -> Result<ReceivedInvocation, RunFailed> {
    let source_error = |error: crate::SourcePolicyError| -> RunFailed {
        RunFailed::Operation(Failure::SourcePolicy(error).into())
    };
    let source: crate::SourceHandle = authority.source(0).map_err(source_error)?;
    let before: crate::SourcePolicySnapshot =
        source.policy_snapshot(peer.remote).map_err(source_error)?;
    let result: Result<ReceivedInvocation, RunFailed> = match control {
        ReceivingGateControl::Observe(owner) => {
            assert!(owner.set(stop.clone()).is_ok());
            let received: Result<ReceivedInvocation, RunFailed> = receive_joined(
                joined,
                None,
                Some(receiving),
                #[cfg(windows)]
                || None,
            );
            let latch: std::sync::MutexGuard<'_, bool> = stop
                .scope
                .stopped
                .try_lock()
                .map_err(|_| RunFailed::Operation(Failure::Control.into()))?;
            assert!(!*latch);
            received
        }
        ReceivingGateControl::StopBeforePolicy(owner) => {
            assert!(owner.set(stop.clone()).is_ok());
            poison_joined_receiving_stop(stop)
                .map_err(|failure: Failure| RunFailed::Operation(failure.into()))?;
            let binding: crate::source_policy::SourceBinding =
                source.bind(peer.remote).map_err(source_error)?;
            crate::source_policy::fixture_while_locked(&binding, || {
                receive_joined(
                    joined,
                    None,
                    Some(receiving),
                    #[cfg(windows)]
                    || None,
                )
            })
            .map_err(source_error)?
        }
    };
    let after: crate::SourcePolicySnapshot =
        source.policy_snapshot(peer.remote).map_err(source_error)?;
    // Snapshot time changes, but receiving must not debit or repair policy records.
    for (original, current) in [before.source(), before.endpoint()]
        .into_iter()
        .zip([after.source(), after.endpoint()])
    {
        assert_eq!(
            (
                original.interval(),
                original.maximum_interval(),
                original.floor(),
                original.refused(),
                original.unavailable(),
                original.revision(),
            ),
            (
                current.interval(),
                current.maximum_interval(),
                current.floor(),
                current.refused(),
                current.unavailable(),
                current.revision(),
            ),
        );
    }
    result
}

/// Observe retained real gates, or refuse Stop before reaching contended policy.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
/// # Panics
/// Fail if either original loses its custody, spends more work or reaches the wrong guard.
fn check_receiving_gates(
    stop_before_policy: bool,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
) -> Result<(), Failure> {
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let source: crate::SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let remote: std::net::SocketAddr = peer.remote;
    let stop_owner: Arc<OnceLock<StopHandle>> = Arc::new(OnceLock::new());
    let probe_stop: Arc<OnceLock<StopHandle>> = Arc::clone(&stop_owner);
    let probes: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let probe_count: Arc<AtomicUsize> = Arc::clone(&probes);
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let mapping: Arc<FixtureMappingOwner> = Arc::new(
        FixtureMappingOwner::new(
            NonZeroU64::MIN,
            FixtureMapping::new(
                peer.expected.clone(),
                start..=cutoff,
                UNCERTAINTY_LIMIT,
                UNCERTAINTY_LIMIT,
                WINDOW,
            ),
        )
        .with_receiving_probe(move || {
            assert!(probe_stop.get().is_some_and(|stop: &StopHandle| {
                matches!(
                    stop.scope.stopped.try_lock(),
                    Err(std::sync::TryLockError::WouldBlock)
                )
            }));
            assert!(matches!(
                source.policy_snapshot(remote),
                Err(crate::SourcePolicyError::Contended)
            ));
            let ordinal: usize = probe_count.fetch_add(1, Ordering::AcqRel);
            assert!(ordinal < 2);
        }),
    );
    let control: ReceivingGateControl = if stop_before_policy {
        ReceivingGateControl::StopBeforePolicy(stop_owner)
    } else {
        ReceivingGateControl::Observe(stop_owner)
    };
    let (report, _originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        admission,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &peer,
            sends_nak: false,
            mapping: &mapping,
            cutoff,
            receiving_at: None,
            foreign_context: None,
            hooks: Hooks::none(),
            gate_control: Some(control),
        },
    )?;
    let (expected, expected_probes): (ProtectedReceiptAdmission, usize) = if stop_before_policy {
        (ProtectedReceiptAdmission::ControlUnavailable, 0)
    } else {
        (ProtectedReceiptAdmission::FixtureHandoff, 2)
    };
    assert_admissions(&report, expected)?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        [
            first.initial_cookie_population(),
            terminal.initial_cookie_population(),
        ],
        [(1, 12), (2, 24)],
    );
    assert_eq!(probes.load(Ordering::Acquire), expected_probes);
    Ok(())
}

/// Keep original Stop and policy custody through both actual mapping transfers.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
#[test]
fn managed_joined_receiving_retains_original_gates_through_mapping_transfer() -> Result<(), Failure>
{
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_receiving_gates(false, &SLOT, &ADMISSION)
}

/// A genuine NTS NAK precedes the ordinary terminal through joined receiving.
/// # Errors
/// Preserve setup, worker, peer or receiving refusal.
/// # Panics
/// Fail if NAK timing, charged work or either original allocation changes.
#[test]
fn managed_joined_receiving_preserves_nak_and_ordinary_originals() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let mapping: Arc<FixtureMappingOwner> = Arc::new(FixtureMappingOwner::new(
        NonZeroU64::MIN,
        FixtureMapping::new(
            peer.expected.clone(),
            start..=cutoff,
            UNCERTAINTY_LIMIT,
            UNCERTAINTY_LIMIT,
            WINDOW,
        ),
    ));
    let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        &ADMISSION,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &peer,
            sends_nak: true,
            mapping: &mapping,
            cutoff,
            receiving_at: None,
            foreign_context: None,
            hooks: Hooks::none(),
            gate_control: None,
        },
    )?;
    assert_admissions(&report, ProtectedReceiptAdmission::FixtureHandoff)?;
    assert!(originals.first_nak_at.is_some());
    assert_eq!(originals.association_work, Some((30, 29, 130_692)));
    assert_eq!((originals.work.0, originals.work.1), (2, 2));
    originals.assert_report(&report)?;
    Ok(())
}

/// A poisoned original Stop wins when the actual policy cell is also contended.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
#[test]
fn managed_joined_receiving_acquires_stop_before_contended_policy() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_receiving_gates(true, &SLOT, &ADMISSION)
}

/// Independently observe one decision for each actual joined ordinary receipt.
/// # Errors
/// Refuse missing first or ordinary terminal history.
/// # Panics
/// Fail when either original differs from the independently selected outcome.
fn assert_admissions(
    report: &ManagedProtectedReport,
    expected: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!([first.admission(), terminal.admission()], [expected; 2]);
    assert!(!first.same_exchange(terminal));
    Ok(())
}

/// Withdraw the first lease, reissue the same evidence and acquire genuinely new receipts.
/// # Errors
/// Preserve equivalent failures from the actual controlled worker and peer.
/// # Panics
/// Fail if reissue revives old receipts or refuses the fresh ones.
#[test]
fn managed_joined_receiving_requires_new_receipts_after_mapping_reissue() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let [first, fresh]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, PairConfigurations::Shared)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let definition: SourceConfigurationSnapshot = first.expected.clone();
    let evidence = move || {
        FixtureMapping::new(
            definition.clone(),
            start..=cutoff,
            UNCERTAINTY_LIMIT,
            UNCERTAINTY_LIMIT,
            WINDOW,
        )
    };
    let mapping: Arc<FixtureMappingOwner> =
        Arc::new(FixtureMappingOwner::new(NonZeroU64::MIN, evidence()));
    let replaced: Arc<FixtureMappingOwner> = Arc::clone(&mapping);
    let mut hooks: Hooks = Hooks::none();
    hooks.before_retire = Some(Box::new(move || {
        assert_eq!(replaced.replace(None), Ok(()));
        assert_eq!(replaced.replace(Some(evidence())), Ok(()));
    }));
    let (old, old_originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        &ADMISSION,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &first,
            sends_nak: false,
            mapping: &mapping,
            cutoff,
            receiving_at: None,
            foreign_context: None,
            hooks,
            gate_control: None,
        },
    )?;
    assert_admissions(&old, ProtectedReceiptAdmission::MappingWithdrawn)?;
    let (new, new_originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        &ADMISSION,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &fresh,
            sends_nak: false,
            mapping: &mapping,
            cutoff,
            receiving_at: None,
            foreign_context: None,
            hooks: Hooks::none(),
            gate_control: None,
        },
    )?;
    assert_admissions(&new, ProtectedReceiptAdmission::FixtureHandoff)?;
    assert_admissions(&old, ProtectedReceiptAdmission::MappingWithdrawn)?;
    // A later genuine acquisition and mapping reissue cannot rewrite either history.
    old_originals.assert_report(&old)?;
    new_originals.assert_report(&new)?;
    let old_first: &ManagedProtectedReceipt = old.first().ok_or(Failure::Control)?;
    let new_first: &ManagedProtectedReceipt = new.first().ok_or(Failure::Control)?;
    assert!(
        old_first
            .configuration()
            .same_configuration(new_first.configuration())
    );
    assert!(!old_first.same_invocation(new_first));
    assert!(!old_first.same_exchange(new_first));
    assert!(old_first.committed_at() <= new_first.committed_at());
    Ok(())
}

/// Each case changes one input while the independent UDP observations stay ordinary.
#[derive(Clone, Copy)]
enum ReceivingFault {
    /// Same-shaped evidence from another actual source slot.
    Foreign,
    /// Context from another genuinely prepared job using the exact same definition.
    ForeignInvocation,
    /// Context from an independently checked definition belonging to a different source.
    ForeignSourceContext,
    /// The validity interval starts at the original exclusive cutoff.
    Validity,
    /// Error one nanosecond above the independent fixture limit.
    Uncertainty,
    /// Joined reading at the original exclusive deadline.
    Late,
    /// The original packet acceptance lies outside the selected age allowance.
    Age,
    /// Exhaustion during eviction permanently withdraws a previously issued revision.
    Exhausted,
    /// Healthy neighboring controlled handoff.
    Healthy,
}

/// Bind the selected single difference and check the receipt's actual disposition.
/// # Errors
/// Preserve actual controlled worker and configuration failures.
/// # Panics
/// Fail if the reached receiving guard differs from the independent expected outcome.
fn check_receiving_fault(
    fault: ReceivingFault,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
) -> Result<(), Failure> {
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    let mapping_source: SourceConfigurationSnapshot = if matches!(fault, ReceivingFault::Foreign) {
        pair_loopback_peer(&mut authority, 1)?.expected
    } else {
        peer.expected.clone()
    };
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let foreign_context: Option<ManagedReceivingContext> =
        prepare_foreign_context(fault, &mut authority, &peer.expected, cutoff)?;
    let mapping_start: Instant = if matches!(fault, ReceivingFault::Validity) {
        cutoff
    } else {
        start
    };
    let uncertainty: Duration = if matches!(fault, ReceivingFault::Uncertainty) {
        Duration::from_nanos(21)
    } else {
        UNCERTAINTY_LIMIT
    };
    let age_limit: Duration = if matches!(fault, ReceivingFault::Age) {
        Duration::ZERO
    } else {
        WINDOW
    };
    let age_read: Instant = cutoff
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let (receiving_at, expected): (Option<Instant>, ProtectedReceiptAdmission) = match fault {
        ReceivingFault::Foreign => (None, ProtectedReceiptAdmission::ForeignMapping),
        ReceivingFault::ForeignInvocation | ReceivingFault::ForeignSourceContext => {
            (None, ProtectedReceiptAdmission::ForeignReceipt)
        }
        ReceivingFault::Validity => (None, ProtectedReceiptAdmission::MappingValidity),
        ReceivingFault::Uncertainty => (None, ProtectedReceiptAdmission::MappingUncertainty),
        ReceivingFault::Late => (Some(cutoff), ProtectedReceiptAdmission::Deadline),
        ReceivingFault::Age => (Some(age_read), ProtectedReceiptAdmission::ReceiptAge),
        ReceivingFault::Exhausted => (None, ProtectedReceiptAdmission::MappingWithdrawn),
        ReceivingFault::Healthy => (None, ProtectedReceiptAdmission::FixtureHandoff),
    };
    let revision: NonZeroU64 = if matches!(fault, ReceivingFault::Exhausted) {
        NonZeroU64::MAX
    } else {
        NonZeroU64::MIN
    };
    let mapping: Arc<FixtureMappingOwner> = Arc::new(FixtureMappingOwner::new(
        revision,
        FixtureMapping::new(
            mapping_source,
            mapping_start..=cutoff,
            uncertainty,
            UNCERTAINTY_LIMIT,
            age_limit,
        ),
    ));
    let hooks: Hooks = if matches!(fault, ReceivingFault::Exhausted) {
        exhaust_before_retirement(&mapping, peer.expected.clone(), start, cutoff)
    } else {
        Hooks::none()
    };
    let (report, _originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        admission,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &peer,
            sends_nak: false,
            mapping: &mapping,
            cutoff,
            receiving_at,
            foreign_context,
            hooks,
            gate_control: None,
        },
    )?;
    assert_admissions(&report, expected)
}

/// Prepare the selected foreign context under the original cutoff without submitting it.
/// # Errors
/// Preserve source setup or real context preparation refusal.
/// # Panics
/// Fail if the different-source fixture does not supply a distinct source identity.
fn prepare_foreign_context(
    fault: ReceivingFault,
    authority: &mut SourcePolicyAuthority,
    original: &SourceConfigurationSnapshot,
    cutoff: Instant,
) -> Result<Option<ManagedReceivingContext>, Failure> {
    let definition: SourceConfigurationSnapshot = match fault {
        ReceivingFault::ForeignInvocation => original.clone(),
        ReceivingFault::ForeignSourceContext => {
            let other: SourceConfigurationSnapshot = pair_loopback_peer(authority, 1)?.expected;
            assert!(
                !other
                    .source_identity()
                    .same_source(original.source_identity())
            );
            other
        }
        ReceivingFault::Foreign
        | ReceivingFault::Validity
        | ReceivingFault::Uncertainty
        | ReceivingFault::Late
        | ReceivingFault::Age
        | ReceivingFault::Exhausted
        | ReceivingFault::Healthy => return Ok(None),
    };
    let foreign: PreparedInvocation = PreparedInvocation::prepare_with_cutoff(
        pair_loopback_config(authority, &definition)?,
        Some(cutoff),
    )
    .map_err(|_| Failure::Control)?;
    Ok(Some(foreign.managed_receiving().ok_or(Failure::Control)?))
}

/// Withdraw the last revision after transport commit and challenge sticky exhaustion.
/// # Panics
/// The hook fails if the exhausted owner permits withdrawal with a new revision or reissue.
fn exhaust_before_retirement(
    mapping: &Arc<FixtureMappingOwner>,
    attempted_reissue: SourceConfigurationSnapshot,
    start: Instant,
    cutoff: Instant,
) -> Hooks {
    let closed: Arc<FixtureMappingOwner> = Arc::clone(mapping);
    let mut hooks: Hooks = Hooks::none();
    hooks.before_retire = Some(Box::new(move || {
        assert_eq!(
            closed.replace(None),
            Err(ProtectedReceiptAdmission::MappingWithdrawn)
        );
        let new: FixtureMapping = FixtureMapping::new(
            attempted_reissue,
            start..=cutoff,
            UNCERTAINTY_LIMIT,
            UNCERTAINTY_LIMIT,
            WINDOW,
        );
        assert_eq!(
            closed.replace(Some(new)),
            Err(ProtectedReceiptAdmission::MappingWithdrawn)
        );
    }));
    hooks
}

/// Exercise changed authority, validity, error, time and revision cases through actual receiving.
/// # Errors
/// Preserve the first failing genuine join or peer observation.
#[test]
fn managed_joined_receiving_checks_mapping_bounds_and_sticky_revision_exhaustion()
-> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 9] = [const { WorkerSlot::new() }; 9];
    static ADMISSIONS: [ProcessAdmission; 9] = [const { ProcessAdmission::new() }; 9];
    let cases: [ReceivingFault; 9] = [
        ReceivingFault::Foreign,
        ReceivingFault::ForeignInvocation,
        ReceivingFault::ForeignSourceContext,
        ReceivingFault::Validity,
        ReceivingFault::Uncertainty,
        ReceivingFault::Late,
        ReceivingFault::Age,
        ReceivingFault::Exhausted,
        ReceivingFault::Healthy,
    ];
    for ((fault, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_receiving_fault(fault, slot, admission)?;
    }
    Ok(())
}
