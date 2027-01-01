// SPDX-License-Identifier: GPL-2.0-only
//! Controlled supplier cases through the real managed join and historical report.

use std::num::NonZeroU64;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};

use time_domain::{EraWindow, LeapDataIdentity, LeapDateScope, LeapHistoryBefore, LeapKnowledge};

use super::{
    Failure, Hooks, LoopbackSuccessor, PairConfigurations, PairLoopbackPeer, PairPeerJoin,
    ProcessAdmission, WorkerSlot, assert_pair_loopback_report_with_nak, pair_loopback_authority,
    pair_loopback_config, pair_loopback_peer, pair_loopback_peers, poison_joined_receiving_stop,
    spawn_pair_loopback_peer_with_nak, submit_pair_loopback,
};
#[cfg(windows)]
use crate::ProtectedTimingObservationRefusal;
use crate::clock_capture::{JobClockBracket, JobClockEvidence};
use crate::nts_ke_experiment::datagram::{
    ManagedProtectedHistory, ProtectedHistory, ReceivedInvocation, receive_joined,
    tests::{LoopbackPeerLeg, serve_managed_loopback_with_replies},
};
use crate::nts_ke_experiment::job::{
    JoinedOutcome, ManagedWorker, PreparedInvocation, ReceivingOutcome, Termination,
};
use crate::nts_ke_experiment::managed_preview::PairPreparation;
use crate::nts_ke_experiment::power_target::{ManagedPowerObservation, PowerTarget};
use crate::nts_ke_experiment::profile::FullAuthenticationBracket;
use crate::nts_ke_experiment::receiving::{
    FixtureLeap, FixtureMapping, FixtureMappingOwner, FixtureNativeCapture, ManagedReceiving,
    ManagedReceivingContext,
};
use crate::nts_ke_experiment::{
    Config, InvocationCompletion, ManagedObservedJob, ManagedSuccessorEffect,
    ManagedSuccessorTerminal, ProtectedPairChart, RunFailed, StopHandle, finish_observing,
    prepare_managed_observed,
};
#[cfg(windows)]
use crate::nts_ke_experiment::{ManagedAdjustmentRead, ManagedClockRead, RawClockAdjustment};
use crate::{
    ManagedProtectedPairReport, ManagedProtectedReceipt, ManagedProtectedReport,
    ManagedProtectedTerminal, ProtectedNativePairRefusal, ProtectedReceiptAdmission, SoftwareClock,
    SourceConfigurationSnapshot, SourcePolicyAuthority, SourceScale,
};
#[cfg(windows)]
use windows_platform_native::{ClockReadError, LeapPresentation};

/// Select an observation after actual worker join, before either receipt transfers.
enum ReceivingGateControl {
    /// Retain the exact prepared Stop owner for read-only probes during receiving.
    Observe(Arc<OnceLock<StopHandle>>),
    /// Make both original gates unavailable to distinguish acquisition precedence.
    StopBeforePolicy(Arc<OnceLock<StopHandle>>),
    /// Lose the original target during receipt transfer while Stop remains healthy.
    PoisonPower,
    /// Withdraw the original revision after join and before either receiving decision.
    ReissueCalendar {
        /// The owner that issued the original lease.
        owner: Arc<FixtureMappingOwner>,
        /// A distinct span for the next lease under the same source configuration.
        replacement: Box<FixtureMapping>,
        /// Visits under the owner's actual lock, including stale-revision refusals.
        visits: Arc<AtomicUsize>,
    },
}

/// Independent receiving-gate fault and healthy neighbor.
#[derive(Clone, Copy)]
enum ReceivingGateCheck {
    /// Observe the actual original guards at the mapping decision.
    Healthy,
    /// Lose Stop with the consuming policy cell contended.
    StopBeforePolicy,
    /// Lose the target while Stop, policy and controlled mapping remain usable.
    PowerUnavailable,
}

/// The fixture independently selects a bounded uncertainty allowance.
const UNCERTAINTY_LIMIT: Duration = Duration::from_nanos(20);
/// Long enough for one or two jobs in the original loopback fixture.
const WINDOW: Duration = Duration::from_secs(10);

/// The one controlled clock evidence source for this receiving case.
enum ReceivingEvidence<'a> {
    /// An actual fixture lease, bound before submission.
    Mapping(&'a Arc<FixtureMappingOwner>),
    /// Numerical clock readings bound to the original allocations after join.
    NativeOrder {
        /// Raw wall and QPC fixtures for the two exact joined histories.
        captures: [FixtureNativeCapture; 2],
        /// Opening and closing clock observations for this original job, when supplied.
        job_brackets: Option<JobClockEvidence>,
        /// Original chart to bind before this managed job starts, when supplied.
        chart: Option<&'a Arc<ProtectedPairChart>>,
        /// Original job reads supplied at the typed receiving seam on Windows.
        #[cfg(windows)]
        clock_reads: Option<&'a [ManagedClockRead; 2]>,
    },
}

impl ReceivingEvidence<'_> {
    /// Bind only the original chart in this independent receiving fixture.
    fn pair(&self) -> Option<PairPreparation<'_>> {
        match self {
            Self::Mapping(_) => None,
            Self::NativeOrder { chart, .. } => chart.map(PairPreparation::first),
        }
    }

    /// Retain the selected modeled observations for this original job.
    #[cfg(windows)]
    fn clock_reads(&self) -> Option<[ManagedClockRead; 2]> {
        match self {
            Self::Mapping(_) => None,
            Self::NativeOrder { clock_reads, .. } => clock_reads.copied(),
        }
    }

    /// Bind the selected fixture lease and closing observation before the worker runs.
    fn prepare_context(
        &self,
        mut receiving: ManagedReceivingContext,
        receiving_at: Option<[Instant; 2]>,
    ) -> ManagedReceivingContext {
        if let Self::Mapping(mapping) = self {
            receiving = receiving.with_fixture_mapping(mapping);
        }
        match receiving_at {
            Some(readings) => receiving.with_observed_pair(readings),
            None => receiving,
        }
    }
}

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
    /// Selected timing inputs for the guarded receiving path.
    evidence: ReceivingEvidence<'a>,
    /// Exclusive cutoff shared by the peer and the actual prepared job.
    cutoff: Instant,
    /// Optional controlled monotonic coordinates for the two guarded final samples.
    receiving_at: Option<[Instant; 2]>,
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
    receive_originals_with_replies(authority, admission, case, None, None)
}

/// Choose which genuine acceptance anchors the second controlled read.
#[derive(Clone, Copy)]
enum TerminalDelay {
    /// Offset from the successor's own acceptance.
    FromTerminal(Duration),
    /// Offset from the earlier packet, independent of successor latency.
    FromFirst(Duration),
}

/// Choose either the two acceptance delays or a read at the terminal commit boundary.
#[derive(Clone, Copy)]
enum JoinedScript {
    /// Select both offsets from the actual authenticated acceptances.
    Acceptance(Duration, TerminalDelay),
    /// Set the initial read around the terminal commit, then advance to commit plus two ticks.
    Commit(std::cmp::Ordering),
}

/// An explicit historical declaration and optional relative
/// processing script for the actual ordinary joined receiver.
struct QualityCase {
    /// No default measurement profile is installed on other receiving cases.
    profile: crate::ExperimentalProfile,
    /// Independently selected delays for the first and terminal receipt.
    delays: Option<JoinedScript>,
}

/// Bind the modeled native captures and optional relative script to the
/// genuine retired histories before projecting either receipt.
/// # Errors
/// Preserve clock range failure before the joined take.
fn joined_context(
    evidence: &ReceivingEvidence<'_>,
    context: ManagedReceivingContext,
    originals: &OriginalJoinedFacts,
    delays: Option<JoinedScript>,
) -> Result<ManagedReceivingContext, RunFailed> {
    let context: ManagedReceivingContext = match evidence {
        ReceivingEvidence::Mapping(_) => context,
        ReceivingEvidence::NativeOrder {
            captures,
            job_brackets,
            ..
        } => context.with_fixture_native_captures(&originals.histories, *captures, *job_brackets),
    };
    let (early, late): (Duration, TerminalDelay) = match delays {
        None => return Ok(context),
        Some(JoinedScript::Commit(order)) => {
            return Ok(
                context.with_pair_clock(Some(Arc::new(super::PairReceivingClock {
                    offsets_ns: super::commit_offsets(order),
                    expires_after_ns: None,
                    reads: [const { OnceLock::new() }; 2],
                }))),
            );
        }
        Some(JoinedScript::Acceptance(initial, terminal)) => (initial, terminal),
    };
    let at = |original: &ManagedProtectedHistory, delay: Duration| -> Result<Instant, RunFailed> {
        original
            .history()
            .receipt()
            .accepted_at()
            .checked_add(delay)
            .ok_or_else(|| RunFailed::Operation(Failure::Deadline.into()))
    };
    let [first, terminal]: &[Arc<ManagedProtectedHistory>; 2] = &originals.histories;
    let closing: Instant = match late {
        TerminalDelay::FromTerminal(delay) => at(terminal, delay)?,
        TerminalDelay::FromFirst(delay) => at(first, delay)?,
    };
    Ok(context.with_observed_pair([at(first, early)?, closing]))
}

/// Drive the independent peer with optional sealed replies and a separately
/// selected historical measurement declaration for the ordinary join.
/// # Errors
/// Preserve the actual source, preparation, peer or receiving fixture failure.
/// # Panics
/// Fail if receiving changes the independently observed original facts or work.
fn receive_originals_with_replies(
    authority: &SourcePolicyAuthority,
    admission: &'static ProcessAdmission,
    case: ReceivingCase<'_>,
    replies: Option<[&'static [u8]; 2]>,
    quality: Option<QualityCase>,
) -> Result<(ManagedProtectedReport, OriginalJoinedFacts), Failure> {
    let ReceivingCase {
        worker,
        power,
        peer,
        sends_nak,
        evidence,
        cutoff,
        receiving_at,
        foreign_context,
        hooks,
        gate_control,
    }: ReceivingCase<'_> = case;
    let delays: Option<JoinedScript> = quality.as_ref().and_then(|case: &QualityCase| case.delays);
    let profile: Option<crate::ExperimentalProfile> = quality.map(|case: QualityCase| case.profile);
    assert!(delays.is_none() || receiving_at.is_none());
    assert!(profile.is_none() || gate_control.is_none());
    let config: Config = pair_loopback_config(authority, &peer.expected)?;
    let ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    }: ManagedObservedJob<'_> = prepare_managed_observed(
        config,
        Some(cutoff),
        worker,
        power,
        evidence.pair(),
        None,
        None,
    )
    .map_err(|_| Failure::Control)?;
    let observed: bool = foreign_context.is_none();
    let receiving: ManagedReceivingContext =
        evidence.prepare_context(foreign_context.unwrap_or(receiving), receiving_at);
    #[cfg(windows)]
    let clock_reads: Option<[ManagedClockRead; 2]> = evidence.clock_reads();
    std::thread::scope(|scope| {
        let peer_job: PairPeerJoin<'_> =
            spawn_receiving_peer(scope, &peer.socket, replies, sends_nak)?;
        let submit = || {
            let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
            submit_pair_loopback(reservation, admission, provider, cutoff, peer.remote, hooks)
        };
        let mut originals: Option<OriginalJoinedFacts> = None;
        let result: Result<ReceivedInvocation, RunFailed> = (|| {
            let joined: ReceivingOutcome = submit()
                .map_err(RunFailed::Submission)?
                .receive()
                .map_err(RunFailed::Collection)?;
            let facts: OriginalJoinedFacts = OriginalJoinedFacts::capture(&joined)
                .map_err(|failure: Failure| RunFailed::Operation(failure.into()))?;
            let receiving: ManagedReceivingContext =
                joined_context(&evidence, receiving, &facts, delays)?;
            let receiving: ManagedReceiving<'_> = if observed {
                ManagedReceiving::Observed {
                    context: &receiving,
                    power: &active,
                }
            } else {
                // Keep the foreign receipt controls at the association and source checks.
                ManagedReceiving::Controlled(&receiving)
            };
            let received: ReceivedInvocation = match gate_control {
                Some(control) => receive_with_gate_control(
                    joined, receiving, power, &stop, authority, peer, control,
                ),
                None => receive_joined(
                    joined,
                    profile,
                    Some(receiving),
                    #[cfg(windows)]
                    || clock_reads,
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

/// Start the original bounded peer with either the standard or claim fixture replies.
/// # Errors
/// Preserve a failure to spawn the independent peer thread.
fn spawn_receiving_peer<'scope, 'env>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    socket: &'env std::net::UdpSocket,
    replies: Option<[&'static [u8]; 2]>,
    sends_nak: bool,
) -> Result<PairPeerJoin<'scope>, Failure> {
    let Some(replies) = replies else {
        return spawn_pair_loopback_peer_with_nak(
            scope,
            socket,
            LoopbackSuccessor::ApplyOrdinary,
            sends_nak,
        );
    };
    std::thread::Builder::new()
        .spawn_scoped(scope, move || {
            serve_managed_loopback_with_replies(socket, replies, true, sends_nak, || {
                Ok(Instant::now())
            })
        })
        .map_err(|_| Failure::Control)
}

/// Apply outside contention only after genuine join, then consume both originals.
/// # Errors
/// Preserve original source custody, Stop poisoning and joined consumer failures.
/// # Panics
/// Fail on lost Stop identity, late or failed reissue, or changed policy records.
fn receive_with_gate_control(
    joined: ReceivingOutcome,
    receiving: ManagedReceiving<'_>,
    power: &PowerTarget,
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
    let receive = || -> Result<ReceivedInvocation, RunFailed> {
        receive_joined(
            joined,
            None,
            Some(receiving),
            #[cfg(windows)]
            || None,
        )
    };
    let result: Result<ReceivedInvocation, RunFailed> =
        match control {
            ReceivingGateControl::Observe(owner) => {
                assert!(owner.set(stop.clone()).is_ok());
                let received: Result<ReceivedInvocation, RunFailed> = receive();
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
                crate::source_policy::fixture_while_locked(&binding, receive)
                    .map_err(source_error)?
            }
            ReceivingGateControl::PoisonPower => {
                power
                    .poison_for_receiving_control()
                    .map_err(|failure: Failure| RunFailed::Operation(failure.into()))?;
                assert!(stop.scope.lock().is_ok_and(
                    |latch: crate::nts_ke_experiment::ScopeGuard<'_>| !latch.is_stopped()
                ));
                receive()
            }
            ReceivingGateControl::ReissueCalendar {
                owner,
                replacement,
                visits,
            } => {
                assert_eq!(visits.load(Ordering::Acquire), 0);
                assert_eq!(owner.replace(None), Ok(()));
                assert_eq!(owner.replace(Some(*replacement)), Ok(()));
                receive()
            }
        };
    let after: crate::SourcePolicySnapshot =
        source.policy_snapshot(peer.remote).map_err(source_error)?;
    // Snapshot time changes, but receiving must not debit or repair policy records.
    assert_retained_restriction(before.source(), after.source());
    assert_retained_restriction(before.endpoint(), after.endpoint());
    result
}

/// Compare the durable source or endpoint record independently of its sampling time.
/// # Panics
/// Fail on a lost charge, changed limit, revision or restriction.
fn assert_retained_restriction(
    original: &crate::SourceRestrictionSnapshot,
    current: &crate::SourceRestrictionSnapshot,
) {
    assert_eq!(original.interval(), current.interval());
    assert_eq!(original.maximum_interval(), current.maximum_interval());
    assert_eq!(original.floor(), current.floor());
    assert_eq!(original.refused(), current.refused());
    assert_eq!(original.unavailable(), current.unavailable());
    assert_eq!(original.revision(), current.revision());
}

/// Observe retained real gates, or refuse Stop before reaching contended policy.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
/// # Panics
/// Fail if either original loses its custody, spends more work or reaches the wrong guard.
fn check_receiving_gates(
    check: ReceivingGateCheck,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
) -> Result<(), Failure> {
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: Arc<PowerTarget> = Arc::new(PowerTarget::new());
    let probe_power: Arc<PowerTarget> = Arc::clone(&power);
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
                start..cutoff,
                UNCERTAINTY_LIMIT,
                UNCERTAINTY_LIMIT,
                WINDOW,
            ),
        )
        .with_receiving_probe(move || {
            assert!(probe_power.receiving_gate_is_held());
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
    let (control, expected, expected_probes): (
        ReceivingGateControl,
        ProtectedReceiptAdmission,
        usize,
    ) = match check {
        ReceivingGateCheck::Healthy => (
            ReceivingGateControl::Observe(stop_owner),
            ProtectedReceiptAdmission::FixtureHandoff,
            2,
        ),
        ReceivingGateCheck::StopBeforePolicy => (
            ReceivingGateControl::StopBeforePolicy(stop_owner),
            ProtectedReceiptAdmission::ControlUnavailable,
            0,
        ),
        ReceivingGateCheck::PowerUnavailable => (
            ReceivingGateControl::PoisonPower,
            ProtectedReceiptAdmission::PowerUnavailable,
            0,
        ),
    };
    let (report, _originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        admission,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &peer,
            sends_nak: false,
            evidence: ReceivingEvidence::Mapping(&mapping),
            cutoff,
            receiving_at: None,
            foreign_context: None,
            hooks: Hooks::none(),
            gate_control: Some(control),
        },
    )?;
    if matches!(check, ReceivingGateCheck::PowerUnavailable) {
        assert_eq!(
            report.power_observation(),
            Some(ManagedPowerObservation::Unavailable)
        );
    }
    assert_admissions(&report, expected)?;
    assert_gate_receipts(&report, check)?;
    assert_eq!(probes.load(Ordering::Acquire), expected_probes);
    Ok(())
}

/// Inspect both ordinary histories after a successful or interrupted take.
/// # Errors
/// Refuse a missing ordinary receipt.
/// # Panics
/// Fail on changed original populations or a clock interval assigned before the gates.
fn assert_gate_receipts(
    report: &ManagedProtectedReport,
    check: ReceivingGateCheck,
) -> Result<(), Failure> {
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
    for receipt in [first, terminal] {
        assert_eq!(
            receipt.age_at_join().is_some(),
            matches!(check, ReceivingGateCheck::Healthy)
        );
        assert_eq!(
            receipt.acceptance_to_join_delay().is_some(),
            matches!(check, ReceivingGateCheck::Healthy)
        );
    }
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
    check_receiving_gates(ReceivingGateCheck::Healthy, &SLOT, &ADMISSION)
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
            start..cutoff,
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
            evidence: ReceivingEvidence::Mapping(&mapping),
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

/// Retain both real joined histories and charge under each adjacent wall-time case.
/// # Errors
/// Preserve fixture refusals, missing histories or failed retirement.
/// # Panics
/// Fail if a leg reversal becomes a joined pair, a between-leg one-tick reversal
/// is accepted, an ordered touching neighbor refuses, modeled extents supply native
/// captures, or history or charge changes.
#[test]
fn managed_joined_receiving_distinguishes_native_wall_order() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
    static ADMISSIONS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
    use ProtectedReceiptAdmission::{
        MappingUnavailable, NativeFiletimeReversed, SourceScaleSmeared, SourceScaleUnknown,
    };

    const BASE: u64 = 134_413_641_600_000_000;
    const TOUCHING: [[u64; 3]; 2] = [[0, 1, 2], [2, 3, 4]];
    struct Scenario {
        /// Wall ticks relative to the same literal origin, in receipt order.
        wall: [[u64; 3]; 2],
        /// Original declaration independently issued before acquisition.
        scale: SourceScale,
        /// Expected receiving result for each original receipt.
        admissions: [ProtectedReceiptAdmission; 2],
        /// Expected comparison when both receipts reach the pair gate.
        pair: Option<Result<(), ProtectedNativePairRefusal>>,
    }
    let cases: [Scenario; 5] = [
        Scenario {
            wall: TOUCHING,
            scale: SourceScale::UnsmearedUtc,
            admissions: [MappingUnavailable; 2],
            pair: Some(Ok(())),
        },
        Scenario {
            wall: TOUCHING,
            scale: SourceScale::Unknown,
            admissions: [SourceScaleUnknown; 2],
            pair: Some(Ok(())),
        },
        Scenario {
            wall: TOUCHING,
            scale: SourceScale::Smeared,
            admissions: [SourceScaleSmeared; 2],
            pair: Some(Ok(())),
        },
        Scenario {
            wall: [[0, 2, 1], [2, 3, 4]],
            scale: SourceScale::Smeared,
            admissions: [NativeFiletimeReversed, SourceScaleSmeared],
            pair: None,
        },
        Scenario {
            wall: [[0, 1, 2], [1, 2, 3]],
            scale: SourceScale::Unknown,
            admissions: [SourceScaleUnknown; 2],
            pair: Some(Err(ProtectedNativePairRefusal::FiletimeReversed)),
        },
    ];
    for ((scenario, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        let worker: ManagedWorker = ManagedWorker::new(slot);
        let power: PowerTarget = PowerTarget::new();
        let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
        let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
        peer.expected = authority
            .replace_source_scale(&peer.expected, scenario.scale)
            .map_err(Failure::SourcePolicy)?;
        let cutoff: Instant = Instant::now()
            .checked_add(WINDOW)
            .ok_or(Failure::Deadline)?;
        let [first_wall, successor_wall]: [[u64; 3]; 2] = scenario.wall;
        let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer: &peer,
                sends_nak: false,
                evidence: ReceivingEvidence::NativeOrder {
                    captures: [
                        FixtureNativeCapture {
                            qpc: 10,
                            filetime: first_wall.map(|delta: u64| BASE + delta),
                        },
                        FixtureNativeCapture {
                            qpc: 11,
                            filetime: successor_wall.map(|delta: u64| BASE + delta),
                        },
                    ],
                    job_brackets: None,
                    chart: None,
                    #[cfg(windows)]
                    clock_reads: None,
                },
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
        )?;
        assert_original_scale(&report, scenario.scale, scenario.admissions)?;
        assert_eq!(report.native_capture_pair(), scenario.pair);
        #[cfg(windows)]
        assert!(report.joined_native_capture_spans().is_none());
        assert_eq!(
            (report.attempted_sends(), report.fully_submitted_sends()),
            (2, 2)
        );
        originals.assert_report(&report)?;
    }
    Ok(())
}

/// Compare the independent scale declaration and the original silent replies.
/// # Errors
/// Refuses a missing original receipt or a nonordinary terminal reply.
/// # Panics
/// Fail on changed scale, leap indication, admission or a lost processing
/// observation when a later scale or native capture check refused the leg.
fn assert_original_scale(
    report: &ManagedProtectedReport,
    scale: SourceScale,
    admissions: [ProtectedReceiptAdmission; 2],
) -> Result<(), Failure> {
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(successor): &ManagedProtectedTerminal =
        report.terminal()
    else {
        return Err(Failure::Control);
    };
    assert_eq!([first.admission(), successor.admission()], admissions);
    for receipt in [first, successor] {
        assert!(receipt.acceptance_to_join_delay().is_some());
        let age: Duration = receipt.age_at_join().ok_or(Failure::Control)?;
        let through_commit: Duration = receipt
            .committed_at()
            .checked_duration_since(receipt.received_at())
            .ok_or(Failure::Control)?;
        assert!(age >= through_commit);
    }
    assert_eq!([first.leap_indicator(), successor.leap_indicator()], [0; 2]);
    assert_eq!(
        [first, successor]
            .map(|receipt: &ManagedProtectedReceipt| { receipt.configuration().declared_scale() }),
        [scale; 2]
    );
    Ok(())
}

/// Check the original job bounds at joined receiving with both authenticated receipts.
/// # Errors
/// Preserve actual source, worker, peer and receiving fixture failures.
/// # Panics
/// Fail if a touching clock edge refuses, an outside receipt completes the pair,
/// a frequency mismatch passes, or original facts or spent work change.
#[test]
fn managed_joined_receiving_requires_original_job_clock_bounds() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    const WALL: u64 = 134_413_641_600_000_000;
    use crate::ProtectedNativeJobCaptureRefusal::{
        AfterClosing, BeforeOpening, FiletimeAfterClosing, FiletimeBeforeOpening, FrequencyChanged,
    };
    use ProtectedReceiptAdmission::{MappingUnavailable, NativeJobCaptures};

    struct Scenario {
        /// The job frequency, compared with the modeled packet frequency of one.
        frequency: NonZeroU64,
        /// QPC tick and ordered FILETIME triplet for each original receipt.
        receipt_captures: [(i64, [u64; 3]); 2],
        /// Each original receipt's expected outcome.
        admissions: [ProtectedReceiptAdmission; 2],
        /// The pair can finish only when both original receipts clear the job guard.
        pair: Option<Result<(), ProtectedNativePairRefusal>>,
    }

    let cases: [Scenario; 6] = [
        Scenario {
            frequency: NonZeroU64::MIN,
            receipt_captures: [(10, [WALL; 3]), (11, [WALL; 3])],
            admissions: [MappingUnavailable; 2],
            pair: Some(Ok(())),
        },
        Scenario {
            frequency: NonZeroU64::MIN,
            receipt_captures: [(9, [WALL; 3]), (11, [WALL; 3])],
            admissions: [NativeJobCaptures(BeforeOpening), MappingUnavailable],
            pair: None,
        },
        Scenario {
            frequency: NonZeroU64::MIN,
            receipt_captures: [(10, [WALL; 3]), (12, [WALL; 3])],
            admissions: [MappingUnavailable, NativeJobCaptures(AfterClosing)],
            pair: None,
        },
        Scenario {
            frequency: NonZeroU64::MIN,
            receipt_captures: [(10, [WALL - 1, WALL, WALL]), (11, [WALL; 3])],
            admissions: [NativeJobCaptures(FiletimeBeforeOpening), MappingUnavailable],
            pair: None,
        },
        Scenario {
            frequency: NonZeroU64::MIN,
            receipt_captures: [(10, [WALL; 3]), (11, [WALL, WALL, WALL + 1])],
            admissions: [MappingUnavailable, NativeJobCaptures(FiletimeAfterClosing)],
            pair: None,
        },
        Scenario {
            frequency: NonZeroU64::new(2).ok_or(Failure::Control)?,
            receipt_captures: [(10, [WALL; 3]), (11, [WALL; 3])],
            admissions: [NativeJobCaptures(FrequencyChanged); 2],
            pair: None,
        },
    ];
    for ((scenario, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        let worker: ManagedWorker = ManagedWorker::new(slot);
        let power: PowerTarget = PowerTarget::new();
        let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
        let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
        let scale: SourceScale = SourceScale::UnsmearedUtc;
        peer.expected = authority
            .replace_source_scale(&peer.expected, scale)
            .map_err(Failure::SourcePolicy)?;
        let cutoff: Instant = Instant::now()
            .checked_add(WINDOW)
            .ok_or(Failure::Deadline)?;
        let captures: [FixtureNativeCapture; 2] = scenario
            .receipt_captures
            .map(|(qpc, filetime): (i64, [u64; 3])| FixtureNativeCapture { qpc, filetime });
        let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer: &peer,
                sends_nak: false,
                evidence: ReceivingEvidence::NativeOrder {
                    captures,
                    job_brackets: Some(JobClockEvidence::fixture([
                        JobClockBracket::fixture(scenario.frequency, [10, 10], WALL),
                        JobClockBracket::fixture(scenario.frequency, [11, 11], WALL),
                    ])),
                    chart: None,
                    #[cfg(windows)]
                    clock_reads: None,
                },
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
        )?;
        assert_original_scale(&report, scale, scenario.admissions)?;
        assert_eq!(report.native_capture_pair(), scenario.pair);
        assert_eq!(
            (report.attempted_sends(), report.fully_submitted_sends()),
            (2, 2),
        );
        originals.assert_report(&report)?;
    }
    Ok(())
}

/// Three native packet wall readings for each of a job's two receipts.
type NativeJobWall = [[u64; 3]; 2];

/// Shared raw FILETIME origin in the controlled native capture pairs.
const PAIR_FILETIME_BASE: u64 = 134_413_641_600_000_000;

/// Receive two genuine worker and packet histories, then assemble their controlled pair.
/// # Errors
/// Preserve original preparation, worker, receiving or peer fixture refusals.
/// # Panics
/// Fail if either report loses original receipt identity or spent work.
fn receive_native_capture_pair(
    [first_wall, second_wall]: [NativeJobWall; 2],
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    #[cfg(windows)] [first_reads, second_reads]: [Option<[ManagedClockRead; 2]>; 2],
) -> Result<ManagedProtectedPairReport, Failure> {
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let [first_peer, second_peer]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, PairConfigurations::Distinct)?;
    let origin: Instant = Instant::now();
    let cutoff: Instant = origin.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let chart: Arc<ProtectedPairChart> = Arc::new(ProtectedPairChart { origin });
    let run = |peer: &PairLoopbackPeer,
               wall: NativeJobWall,
               ticks: [i64; 2],
               #[cfg(windows)] clock_reads: Option<&[ManagedClockRead; 2]>| {
        let [first, successor]: NativeJobWall = wall;
        let [first_tick, successor_tick]: [i64; 2] = ticks;
        let captures: [FixtureNativeCapture; 2] =
            [(first, first_tick), (successor, successor_tick)].map(
                |(points, qpc): ([u64; 3], i64)| FixtureNativeCapture {
                    qpc,
                    filetime: points.map(|delta: u64| PAIR_FILETIME_BASE + delta),
                },
            );
        // Bind the same original reads to the member containment check.
        // Unavailable brackets leave their original typed faults in clock_reads.
        #[cfg(windows)]
        let job_brackets: Option<JobClockEvidence> =
            clock_reads.and_then(|[opening, closing]: &[ManagedClockRead; 2]| {
                Some(JobClockEvidence::fixture([
                    opening.job_clock.ok()?,
                    closing.job_clock.ok()?,
                ]))
            });
        receive_originals(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer,
                sends_nak: false,
                evidence: ReceivingEvidence::NativeOrder {
                    captures,
                    #[cfg(windows)]
                    job_brackets,
                    #[cfg(not(windows))]
                    job_brackets: None,
                    chart: Some(&chart),
                    #[cfg(windows)]
                    clock_reads,
                },
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
        )
    };
    let (first, first_originals): (ManagedProtectedReport, OriginalJoinedFacts) = run(
        &first_peer,
        first_wall,
        [10, 11],
        #[cfg(windows)]
        first_reads.as_ref(),
    )?;
    let (second, second_originals): (ManagedProtectedReport, OriginalJoinedFacts) = run(
        &second_peer,
        second_wall,
        [12, 13],
        #[cfg(windows)]
        second_reads.as_ref(),
    )?;
    let pair: ManagedProtectedPairReport =
        ManagedProtectedPairReport::from_fixture_jobs(first, second, chart);
    assert_eq!(pair.power_observation_between_jobs(), None);
    first_originals.assert_report(pair.first())?;
    second_originals.assert_report(
        pair.second()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?,
    )?;
    Ok(pair)
}

/// Compare original checked spans from two independently joined jobs.
/// # Errors
/// Preserve any actual fixture acquisition or managed receiving refusal.
/// # Panics
/// Fail if an original within-job or between-job refusal becomes valid order,
/// a touching boundary refuses, or any historical receipt or charge changes.
#[test]
fn managed_joined_native_captures_gate_order_across_two_jobs() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static ADMISSIONS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];

    type Order = Option<Result<(), ProtectedNativePairRefusal>>;
    type Scenario = ([NativeJobWall; 2], [Order; 2], Order);
    let pass: Order = Some(Ok(()));
    let reverse: Order = Some(Err(ProtectedNativePairRefusal::FiletimeReversed));
    let cases: [Scenario; 4] = [
        (
            [[[0, 1, 2], [2, 3, 4]], [[4, 5, 6], [6, 7, 8]]],
            [pass, pass],
            pass,
        ),
        (
            [[[0, 1, 2], [2, 3, 4]], [[3, 4, 5], [5, 6, 7]]],
            [pass, pass],
            reverse,
        ),
        (
            [[[0, 1, 2], [2, 3, 4]], [[4, 5, 6], [5, 7, 8]]],
            [pass, reverse],
            reverse,
        ),
        (
            [[[0, 1, 2], [2, 3, 4]], [[4, 6, 5], [6, 7, 8]]],
            [pass, None],
            None,
        ),
    ];
    for (((wall, expected_jobs, expected), slot), admission) in
        cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS)
    {
        let pair: ManagedProtectedPairReport = receive_native_capture_pair(
            wall,
            slot,
            admission,
            #[cfg(windows)]
            [None; 2],
        )?;
        let second: &ManagedProtectedReport = pair
            .second()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        assert_capture_pair_results(&pair, second, expected_jobs, expected);
    }
    Ok(())
}

/// Name, original job readings, between-job result and any second member packet refusal.
#[cfg(windows)]
type ManagedClockBoundaryCase = (
    &'static str,
    [Option<[ManagedClockRead; 2]>; 2],
    Result<(), ProtectedTimingObservationRefusal>,
    Option<crate::ProtectedNativeJobCaptureRefusal>,
);

/// Construct one retained bracket with the fixed compatible clock settings.
#[cfg(windows)]
fn managed_boundary_read(qpc: [i64; 2], wall: u64, frequency: NonZeroU64) -> ManagedClockRead {
    ManagedClockRead {
        presentation: Ok(LeapPresentation::Compatibility),
        adjustment: ManagedAdjustmentRead::Scripted(RawClockAdjustment {
            adjustment: 5,
            increment: 7,
            periodic_adjustment_disabled: true,
        }),
        job_clock: Ok(JobClockBracket::fixture(
            frequency,
            qpc,
            PAIR_FILETIME_BASE + wall,
        )),
    }
}

/// Select the original boundary readings and their independently expected diagnostic.
#[cfg(windows)]
fn managed_clock_boundary_cases() -> [ManagedClockBoundaryCase; 10] {
    use self::managed_boundary_read as read;
    use crate::ProtectedNativeJobCaptureRefusal;
    use ProtectedNativePairRefusal::{CaptureOrder, FiletimeReversed, FrequencyChanged};
    use ProtectedTimingObservationRefusal::{
        AdjustmentReadFailed, BetweenJobsClockOrder, ClosingClockRead, OpeningClockRead,
        UnsupportedPresentation,
    };

    let hz: NonZeroU64 = NonZeroU64::MIN;
    let first_open: ManagedClockRead = read([5, 6], 0, hz);
    let first_close: ManagedClockRead = read([11, 11], 7, hz);
    let first_close_touching: ManagedClockRead = read([11, 12], 7, hz);
    let second_open: ManagedClockRead = read([12, 12], 7, hz);
    let second_close: ManagedClockRead = read([14, 15], 13, hz);
    let first_failed: ManagedClockRead = ManagedClockRead {
        job_clock: Err(ClockReadError::After(41)),
        ..first_close
    };
    let second_failed: ManagedClockRead = ManagedClockRead {
        job_clock: Err(ClockReadError::Before(42)),
        ..second_open
    };
    let reads = |closing: ManagedClockRead,
                 opening: ManagedClockRead|
     -> [Option<[ManagedClockRead; 2]>; 2] {
        [Some([first_open, closing]), Some([opening, second_close])]
    };
    let adjustment_failed: ManagedClockRead = ManagedClockRead {
        adjustment: ManagedAdjustmentRead::Native(Err(43)),
        ..first_failed
    };
    let unsupported: ManagedClockRead = ManagedClockRead {
        presentation: Ok(LeapPresentation::SixtySecond),
        ..second_failed
    };
    [
        (
            "touching QPC endpoints and equal FILETIME",
            reads(first_close_touching, second_open),
            Ok(()),
            None,
        ),
        (
            "increase",
            reads(first_close, read([12, 12], 8, hz)),
            Ok(()),
            None,
        ),
        (
            "one FILETIME tick lower",
            reads(first_close, read([12, 12], 6, hz)),
            Err(BetweenJobsClockOrder(FiletimeReversed)),
            None,
        ),
        (
            "one QPC tick overlaps",
            reads(first_close_touching, read([11, 12], 8, hz)),
            Err(BetweenJobsClockOrder(CaptureOrder)),
            None,
        ),
        (
            "second opening overlaps first packet",
            reads(first_close, read([12, 13], 8, hz)),
            Ok(()),
            Some(ProtectedNativeJobCaptureRefusal::BeforeOpening),
        ),
        (
            "different frequency before QPC and FILETIME",
            reads(
                first_close_touching,
                read([11, 12], 6, NonZeroU64::MIN.saturating_add(1)),
            ),
            Err(BetweenJobsClockOrder(FrequencyChanged)),
            Some(ProtectedNativeJobCaptureRefusal::FrequencyChanged),
        ),
        (
            "first closing read failed before second opening",
            reads(first_failed, second_failed),
            Err(ClosingClockRead(ClockReadError::After(41))),
            None,
        ),
        (
            "second opening read failed",
            reads(first_close, second_failed),
            Err(OpeningClockRead(ClockReadError::Before(42))),
            None,
        ),
        (
            "settings before clock brackets",
            reads(adjustment_failed, second_failed),
            Err(AdjustmentReadFailed),
            None,
        ),
        (
            "presentation before adjustment and clock brackets",
            reads(adjustment_failed, unsupported),
            Err(UnsupportedPresentation),
            None,
        ),
    ]
}

/// Compare retained first-closing and second-opening coordinates from real joined reports.
/// # Errors
/// Preserve fixture setup, worker and original peer failures.
/// # Panics
/// Fail if job clock order is lost or confused with the independent packet capture order.
#[cfg(windows)]
#[test]
fn managed_joined_clock_reads_gate_order_across_two_jobs() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 10] = [const { WorkerSlot::new() }; 10];
    static ADMISSIONS: [ProcessAdmission; 10] = [const { ProcessAdmission::new() }; 10];
    const WALL: [NativeJobWall; 2] = [[[0, 1, 2], [2, 3, 4]], [[9, 10, 11], [11, 12, 13]]];
    for (((name, reads, expected, second_packet_refusal), slot), admission) in
        managed_clock_boundary_cases()
            .into_iter()
            .zip(&SLOTS)
            .zip(&ADMISSIONS)
    {
        let pair: ManagedProtectedPairReport =
            receive_native_capture_pair(WALL, slot, admission, reads)?;
        let second: &ManagedProtectedReport = pair
            .second()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?;
        let packet_order: Option<Result<(), ProtectedNativePairRefusal>> =
            match second_packet_refusal {
                Some(refusal) => {
                    let first_packet: &ManagedProtectedReceipt =
                        second.first().ok_or(Failure::Control)?;
                    assert_eq!(
                        first_packet.admission(),
                        ProtectedReceiptAdmission::NativeJobCaptures(refusal),
                        "{name}"
                    );
                    None
                }
                None => Some(Ok(())),
            };
        assert_eq!(pair.first().native_capture_pair(), Some(Ok(())), "{name}");
        assert_eq!(second.native_capture_pair(), packet_order, "{name}");
        assert_eq!(pair.native_capture_order(), packet_order, "{name}");
        if matches!(
            expected,
            Ok(()) | Err(ProtectedTimingObservationRefusal::BetweenJobsClockOrder(_))
        ) {
            assert_eq!(pair.first().check_timing_observations(), Ok(()), "{name}");
            assert_eq!(second.check_timing_observations(), Ok(()), "{name}");
        }
        assert!(matches!(pair.nominal_references(), Ok(Some(_))), "{name}");
        assert_eq!(
            pair.clock_observations_between_jobs(),
            Some(expected),
            "{name}"
        );
    }
    Ok(())
}

/// Confirm separate native capture order and clock-observation decisions.
/// # Panics
/// Fails if missing clock reads alter the nominal references or capture results,
/// or if the pair accepts the absent clock observations.
fn assert_capture_pair_results(
    pair: &ManagedProtectedPairReport,
    second: &ManagedProtectedReport,
    expected_jobs: [Option<Result<(), ProtectedNativePairRefusal>>; 2],
    expected: Option<Result<(), ProtectedNativePairRefusal>>,
) {
    assert!(matches!(pair.nominal_references(), Ok(Some(_))));
    assert_eq!(
        [
            pair.first().native_capture_pair(),
            second.native_capture_pair()
        ],
        expected_jobs
    );
    assert_eq!(pair.native_capture_order(), expected);
    #[cfg(windows)]
    assert_eq!(
        pair.clock_observations_between_jobs(),
        Some(Err(
            ProtectedTimingObservationRefusal::PresentationUnavailable
        ))
    );
}

/// A poisoned original Stop wins when the actual policy cell is also contended.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
#[test]
fn managed_joined_receiving_acquires_stop_before_contended_policy() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_receiving_gates(ReceivingGateCheck::StopBeforePolicy, &SLOT, &ADMISSION)
}

/// A lost original power gate refuses both receipts before the mapping owner.
/// # Errors
/// Preserve genuine source, worker, peer and joined receiving failures.
#[test]
fn managed_joined_receiving_refuses_an_unobservable_power_binding() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_receiving_gates(ReceivingGateCheck::PowerUnavailable, &SLOT, &ADMISSION)
}

/// Supply increasing native capture triples without granting a mapping lease.
const fn ordered_native_evidence() -> ReceivingEvidence<'static> {
    ReceivingEvidence::NativeOrder {
        captures: [
            FixtureNativeCapture {
                qpc: 1,
                filetime: [1, 2, 3],
            },
            FixtureNativeCapture {
                qpc: 2,
                filetime: [4, 5, 6],
            },
        ],
        job_brackets: None,
        chart: None,
        #[cfg(windows)]
        clock_reads: None,
    }
}

/// Monotonic read pairs relative to the same original exclusive job cutoff.
#[derive(Clone, Copy)]
enum JoinedReadOrder {
    /// Only the terminal receipt has a usable observation.
    BeforeFirstCommit,
    /// Equal readings preserve both observations.
    Equal,
    /// Both readings advance inside the original deadline.
    Forward,
    /// Each reading alone is timely, but the second precedes the first.
    Backward,
    /// A timely-looking successor cannot revive an already expired job.
    AfterExpiry,
    /// A timely first read cannot extend the deadline for the terminal leg.
    PastCutoff,
}

/// Record only the controlled pair outcome, without retaining any live gate.
/// # Panics
/// Fail on a second observation for this one joined job.
fn pair_observer(
    pair: &Arc<OnceLock<ProtectedReceiptAdmission>>,
) -> impl Fn(ProtectedReceiptAdmission) + Send + Sync + 'static {
    let observation: Arc<OnceLock<ProtectedReceiptAdmission>> = Arc::clone(pair);
    move |decision: ProtectedReceiptAdmission| {
        assert!(observation.set(decision).is_ok());
    }
}

/// Select the actual caller's undeclared path separately from numerical fixtures.
#[derive(Clone, Copy)]
enum JoinedDeclaration {
    /// No measurement declaration and no mapping.
    Absent,
    /// Conditional arithmetic without a mapping.
    Profile,
    /// Conditional arithmetic with a controlled mapping.
    ProfileAndLease,
}

impl JoinedDeclaration {
    /// Select the original measurement profile independently of processing time.
    /// # Errors
    /// Propagate a failed loopback profile before any acquisition starts.
    fn quality(self) -> Result<Option<QualityCase>, Failure> {
        match self {
            Self::Absent => Ok(None),
            Self::Profile | Self::ProfileAndLease => Ok(Some(QualityCase {
                profile: super::valid_loopback_measurement_profile()?,
                delays: None,
            })),
        }
    }
}

/// Compare the same two genuine ordinary completions with independent final reads.
/// # Errors
/// Preserve source, arithmetic, acquisition, joined take or projection failures.
/// # Panics
/// Fail on changed work, a misclassified early read or an admitted reversal.
fn check_joined_read_order(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    order: JoinedReadOrder,
    declaration: JoinedDeclaration,
) -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{Deadline, FixtureHandoff, MappingUnavailable};

    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    peer.expected = authority
        .replace_source_scale(&peer.expected, SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let earlier: Instant = cutoff
        .checked_sub(Duration::from_nanos(2))
        .ok_or(Failure::Deadline)?;
    let last: Instant = cutoff
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let with_lease: bool = matches!(declaration, JoinedDeclaration::ProfileAndLease);
    let owner: Arc<FixtureMappingOwner>;
    let pair: Arc<OnceLock<ProtectedReceiptAdmission>> = Arc::new(OnceLock::new());
    let (evidence, timely): (ReceivingEvidence<'_>, ProtectedReceiptAdmission) = if with_lease {
        owner = Arc::new(
            FixtureMappingOwner::new(
                NonZeroU64::MIN,
                FixtureMapping::new(
                    peer.expected.clone(),
                    start..cutoff,
                    UNCERTAINTY_LIMIT,
                    UNCERTAINTY_LIMIT,
                    WINDOW,
                ),
            )
            .with_pair_probe(pair_observer(&pair)),
        );
        (ReceivingEvidence::Mapping(&owner), FixtureHandoff)
    } else {
        (ordered_native_evidence(), MappingUnavailable)
    };
    let (readings, expected): ([Instant; 2], [ProtectedReceiptAdmission; 2]) = match order {
        JoinedReadOrder::BeforeFirstCommit => (
            [
                start
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
                last,
            ],
            [Deadline, timely],
        ),
        JoinedReadOrder::Equal => ([last, last], [timely, timely]),
        JoinedReadOrder::Forward => ([earlier, last], [timely, timely]),
        JoinedReadOrder::Backward => ([last, earlier], [timely, Deadline]),
        JoinedReadOrder::AfterExpiry => ([cutoff, last], [Deadline, Deadline]),
        JoinedReadOrder::PastCutoff => {
            let late: Instant = cutoff
                .checked_add(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?;
            ([last, late], [timely, Deadline])
        }
    };
    let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) =
        receive_originals_with_replies(
            &authority,
            admission,
            ReceivingCase {
                worker: &ManagedWorker::new(slot),
                power: &PowerTarget::new(),
                peer: &peer,
                sends_nak: false,
                evidence,
                cutoff,
                receiving_at: Some(readings),
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
            None,
            declaration.quality()?,
        )?;
    originals.assert_report(&report)?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert!(!first.same_exchange(terminal));
    assert!(first.committed_at() <= earlier && terminal.committed_at() <= earlier);
    assert_eq!([first.admission(), terminal.admission()], expected);
    let paired: bool =
        with_lease && matches!(order, JoinedReadOrder::Equal | JoinedReadOrder::Forward);
    assert_eq!(pair.get().copied(), paired.then_some(FixtureHandoff));
    let endpoints: [Option<Instant>; 2] = match order {
        JoinedReadOrder::BeforeFirstCommit => {
            assert!(readings[0] < first.committed_at());
            [None, Some(last)]
        }
        JoinedReadOrder::Equal => [Some(last), Some(last)],
        JoinedReadOrder::Forward => [Some(earlier), Some(last)],
        JoinedReadOrder::Backward | JoinedReadOrder::PastCutoff => [Some(last), None],
        JoinedReadOrder::AfterExpiry => [None, None],
    };
    assert_joined_ages(&report, &originals, endpoints, declaration)?;
    originals.assert_report(&report)
}

/// Compare each delayed calculation against the original pre-projection
/// endpoints. Subtract directly across the entire span, independently of
/// the two intervals that the original receipt combines.
/// # Errors
/// Preserve unavailable measurements, missing legs and quality refusals.
/// # Panics
/// Fail on a substituted timestamp, lost age, renewed freshness or crossed leg.
fn assert_joined_ages(
    report: &ManagedProtectedReport,
    originals: &OriginalJoinedFacts,
    endpoints: [Option<Instant>; 2],
    declaration: JoinedDeclaration,
) -> Result<(), Failure> {
    let assumptions: crate::DeclaredQualityAssumptions =
        super::loopback_quality_assumptions(131_072.0)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let common: Option<[Duration; 2]> = if let [Some(open), Some(close)] = endpoints
        && open >= originals.histories[1].history().committed_at()
    {
        assert!(open <= close);
        let [a, b]: [Option<Duration>; 2] =
            originals
                .histories
                .each_ref()
                .map(|original: &Arc<ManagedProtectedHistory>| {
                    let [_, _, receive]: [SoftwareClock; 3] = original.history().captures();
                    close.checked_duration_since(receive.monotonic_after())
                });
        Some([a.ok_or(Failure::Control)?, b.ok_or(Failure::Control)?])
    } else {
        None
    };
    assert_eq!(report.receive_ages_at_terminal_join(), common);
    for (((original, endpoint), receipt), result) in originals
        .histories
        .iter()
        .zip(endpoints)
        .zip([first, terminal])
        .zip([
            report.first_quality(&assumptions),
            report.terminal_quality(&assumptions),
        ])
    {
        let history: &ProtectedHistory = original.history();
        let accepted: Instant = history.receipt().accepted_at();
        let [_, _, receive]: [SoftwareClock; 3] = history.captures();
        let captured: Instant = receive.monotonic_after();
        assert_eq!(
            receipt.acceptance_to_join_delay(),
            endpoint.and_then(|at: Instant| at.checked_duration_since(accepted))
        );
        let age: Option<Duration> =
            endpoint.and_then(|at: Instant| at.checked_duration_since(captured));
        assert_eq!(receipt.age_at_join(), age);
        let outcome: Result<
            crate::ConditionalQuality<'_, ManagedProtectedReceipt>,
            crate::QualityRefusal,
        > = result.ok_or(Failure::Control)?;
        if matches!(declaration, JoinedDeclaration::Absent) {
            assert!(matches!(
                outcome,
                Err(crate::QualityRefusal::Measurement(
                    crate::MeasurementRefusal::Unavailable
                ))
            ));
            continue;
        }
        let quality: crate::ConditionalQuality<'_, ManagedProtectedReceipt> =
            outcome.map_err(|_| Failure::Control)?;
        assert!(std::ptr::eq(quality.original_receipt(), receipt));
        assert_eq!(
            accepted.checked_duration_since(captured),
            Some(quality.acquisition_age())
        );
        assert_eq!(quality.age_at_join(), age);
    }
    Ok(())
}

/// Exercise both clock consumers using separate worker slots and real receipts.
/// # Errors
/// Preserve the first incomplete acquisition or missing receipt.
fn check_joined_reads(
    order: JoinedReadOrder,
    slots: &'static [WorkerSlot; 2],
    admissions: &'static [ProcessAdmission; 2],
) -> Result<(), Failure> {
    let declarations: [JoinedDeclaration; 2] = [
        JoinedDeclaration::Profile,
        JoinedDeclaration::ProfileAndLease,
    ];
    for ((slot, admission), declaration) in slots.iter().zip(admissions).zip(declarations) {
        check_joined_read_order(slot, admission, order, declaration)?;
    }
    Ok(())
}

/// The original joined receiving guards must admit equal consecutive readings.
/// # Errors
/// Preserve the original peer, job or projection refusal.
#[test]
fn managed_joined_read_order_equal() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    check_joined_reads(JoinedReadOrder::Equal, &SLOTS, &ADMISSIONS)
}

/// Exercise a two-second inclusive fixture allowance. Observe the pair only
/// under the same controlled mapping as the individual packet decisions.
/// # Errors
/// Preserve setup, peer, clock and missing-leg failures.
/// # Panics
/// Require both historical dispositions, full original work and the separate
/// decision at the terminal read, even if only the retained row has expired.
fn check_joined_age_limit(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    script: JoinedScript,
    expected_pair: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    peer.expected = authority
        .replace_source_scale(&peer.expected, SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    let pair: Arc<OnceLock<ProtectedReceiptAdmission>> = Arc::new(OnceLock::new());
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let mapping: Arc<FixtureMappingOwner> = Arc::new(
        FixtureMappingOwner::new(
            NonZeroU64::MIN,
            FixtureMapping::new(
                peer.expected.clone(),
                start..cutoff,
                UNCERTAINTY_LIMIT,
                UNCERTAINTY_LIMIT,
                Duration::from_secs(2),
            ),
        )
        .with_pair_probe(pair_observer(&pair)),
    );
    let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) =
        receive_originals_with_replies(
            &authority,
            admission,
            ReceivingCase {
                worker: &ManagedWorker::new(slot),
                power: &PowerTarget::new(),
                peer: &peer,
                sends_nak: false,
                evidence: ReceivingEvidence::Mapping(&mapping),
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
            None,
            Some(QualityCase {
                profile: super::valid_loopback_measurement_profile()?,
                delays: Some(script),
            }),
        )?;
    assert_retained_observations(&report, &originals, script, &pair, expected_pair)
}

/// Compare the independent processing script with individual and joint outcomes.
/// # Errors
/// Preserve missing receipts, clock arithmetic and historical quality refusals.
/// # Panics
/// Fail on a renewed age or changed history, or when early processing admits the pair.
fn assert_retained_observations(
    report: &ManagedProtectedReport,
    originals: &OriginalJoinedFacts,
    script: JoinedScript,
    pair: &OnceLock<ProtectedReceiptAdmission>,
    expected_pair: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    let [a, b]: &[Arc<ManagedProtectedHistory>; 2] = &originals.histories;
    let earlier: Instant = a.history().receipt().accepted_at();
    let later: Instant = b.history().receipt().accepted_at();
    let (early, late): (Duration, TerminalDelay) = match script {
        JoinedScript::Acceptance(initial, terminal) => (initial, terminal),
        JoinedScript::Commit(order) => {
            use std::cmp::Ordering::{Equal, Greater, Less};

            let commit: Instant = b.history().committed_at();
            let opening: Instant = match order {
                Less => commit.checked_sub(Duration::from_nanos(1)),
                Equal => Some(commit),
                Greater => commit.checked_add(Duration::from_nanos(1)),
            }
            .ok_or(Failure::Deadline)?;
            let closing: Instant = commit
                .checked_add(Duration::from_nanos(2))
                .ok_or(Failure::Deadline)?;
            assert!(a.history().committed_at() < commit && a.history().committed_at() <= opening);
            assert_eq!(first.admission(), ProtectedReceiptAdmission::FixtureHandoff);
            assert_eq!(
                terminal.admission(),
                ProtectedReceiptAdmission::FixtureHandoff
            );
            assert_eq!(pair.get(), Some(&expected_pair), "joint handoff order");
            assert_joined_ages(
                report,
                originals,
                [Some(opening), Some(closing)],
                JoinedDeclaration::ProfileAndLease,
            )?;
            return originals.assert_report(report);
        }
    };
    let opening: Instant = earlier.checked_add(early).ok_or(Failure::Deadline)?;
    assert!(earlier < later && terminal.committed_at() <= opening);
    let (closing, expected_terminal): (Instant, ProtectedReceiptAdmission) = match late {
        TerminalDelay::FromTerminal(_) => (
            later
                .checked_add(Duration::new(2, 1))
                .ok_or(Failure::Deadline)?,
            ProtectedReceiptAdmission::ReceiptAge,
        ),
        TerminalDelay::FromFirst(_) => {
            let excess: u32 = u32::from(expected_pair == ProtectedReceiptAdmission::ReceiptAge);
            let end: Instant = earlier
                .checked_add(Duration::new(2, excess))
                .ok_or(Failure::Deadline)?;
            assert!(
                end.checked_duration_since(later)
                    .is_some_and(|age: Duration| age <= Duration::from_secs(2))
            );
            (end, ProtectedReceiptAdmission::FixtureHandoff)
        }
    };
    assert_eq!(first.admission(), ProtectedReceiptAdmission::FixtureHandoff);
    assert_eq!(terminal.admission(), expected_terminal);
    assert_eq!(pair.get(), Some(&expected_pair));
    assert_joined_ages(
        report,
        originals,
        [Some(opening), Some(closing)],
        JoinedDeclaration::ProfileAndLease,
    )?;
    originals.assert_report(report)
}

/// The original joined receiving guards must admit an advance ending one nanosecond before cutoff.
/// # Errors
/// Preserve the original peer, job or projection refusal.
#[test]
fn managed_joined_read_order_forward() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    static AGE_SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static AGE_ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    static UNDECLARED_SLOT: WorkerSlot = WorkerSlot::new();
    static UNDECLARED_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_joined_read_order(
        &UNDECLARED_SLOT,
        &UNDECLARED_ADMISSION,
        JoinedReadOrder::Forward,
        JoinedDeclaration::Absent,
    )?;
    check_joined_reads(JoinedReadOrder::Forward, &SLOTS, &ADMISSIONS)?;
    let scripts: [(Duration, TerminalDelay, ProtectedReceiptAdmission); 3] = [
        (
            Duration::from_secs(2),
            TerminalDelay::FromTerminal(Duration::from_nanos(2_000_000_001)),
            ProtectedReceiptAdmission::ReceiptAge,
        ),
        (
            Duration::from_secs(1),
            TerminalDelay::FromFirst(Duration::from_nanos(2_000_000_000)),
            ProtectedReceiptAdmission::FixtureHandoff,
        ),
        (
            Duration::from_secs(1),
            TerminalDelay::FromFirst(Duration::from_nanos(2_000_000_001)),
            ProtectedReceiptAdmission::ReceiptAge,
        ),
    ];
    for ((slot, admission), (delay, terminal, decision)) in
        AGE_SLOTS.iter().zip(&AGE_ADMISSIONS).zip(scripts)
    {
        check_joined_age_limit(
            slot,
            admission,
            JoinedScript::Acceptance(delay, terminal),
            decision,
        )?;
    }
    Ok(())
}

/// Neither a reversed second read nor a valid second read after a premature
/// first one can establish both ages at a common endpoint.
/// # Errors
/// Preserve the original peer, job or projection refusal.
#[test]
fn managed_joined_read_order_backward() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    static EARLY: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    use ProtectedReceiptAdmission::{Deadline, FixtureHandoff};
    use std::cmp::Ordering::{Equal, Greater, Less};

    static COMMIT_SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static COMMIT_ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let cases: [(std::cmp::Ordering, ProtectedReceiptAdmission); 3] = [
        (Equal, FixtureHandoff),
        (Greater, FixtureHandoff),
        (Less, Deadline),
    ];
    check_joined_reads(JoinedReadOrder::Backward, &SLOTS, &ADMISSIONS)?;
    for ((slot, admission), (order, expected)) in
        COMMIT_SLOTS.iter().zip(&COMMIT_ADMISSIONS).zip(cases)
    {
        check_joined_age_limit(slot, admission, JoinedScript::Commit(order), expected)?;
    }
    check_joined_read_order(
        &EARLY,
        &ADMISSION,
        JoinedReadOrder::BeforeFirstCommit,
        JoinedDeclaration::Absent,
    )
}

/// The cutoff stays expired through a rewind. A timely first read also
/// cannot admit a terminal read one nanosecond past the same cutoff.
/// # Errors
/// Preserve the original peer, job or projection refusal.
#[test]
fn managed_joined_read_order_after_expiry() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    static LATE_SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static LATE_ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    check_joined_reads(JoinedReadOrder::AfterExpiry, &SLOTS, &ADMISSIONS)?;
    check_joined_reads(JoinedReadOrder::PastCutoff, &LATE_SLOTS, &LATE_ADMISSIONS)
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

/// Two distinct interruptions of the same joined job.
#[derive(Clone, Copy)]
enum ReissueAt {
    /// Withdraw before either receipt reaches the collector.
    Retirement,
    /// Withdraw after one successful decision and before the next gates.
    SecondReceipt,
}

/// Inspect the old historical legs independently of any subsequent job.
/// # Errors
/// Refuse missing ordinary history.
/// # Panics
/// A withdrawn leg cannot reach its processing read. Keep the first
/// decision and its original delay when withdrawal happened later.
fn original_reissue_delay(
    report: &ManagedProtectedReport,
    expected_first: ProtectedReceiptAdmission,
) -> Result<Option<Duration>, Failure> {
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert!(!first.same_exchange(terminal));
    assert_eq!(first.admission(), expected_first);
    assert_eq!(
        terminal.admission(),
        ProtectedReceiptAdmission::MappingWithdrawn
    );
    assert_eq!(terminal.acceptance_to_join_delay(), None);
    assert_eq!(terminal.age_at_join(), None);
    assert_eq!(report.receive_ages_at_terminal_join(), None);
    let delay: Option<Duration> = first.acceptance_to_join_delay();
    assert_eq!(first.age_at_join().is_some(), delay.is_some());
    assert_eq!(
        delay.is_some(),
        expected_first == ProtectedReceiptAdmission::FixtureHandoff
    );
    Ok(delay)
}

/// Withdraw and reissue identical evidence. Schedule from receipt visits,
/// independently of retained history, clock samples and mapping outcomes.
/// # Errors
/// Propagate actual worker, peer and projection refusals.
/// # Panics
/// Require zero old pair observations and exactly one for the new invocation.
fn check_mapping_reissue(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    when: ReissueAt,
    expected_first: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let worker: ManagedWorker = ManagedWorker::new(slot);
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
            start..cutoff,
            UNCERTAINTY_LIMIT,
            UNCERTAINTY_LIMIT,
            WINDOW,
        )
    };
    let pair: Arc<OnceLock<ProtectedReceiptAdmission>> = Arc::new(OnceLock::new());
    let owner: FixtureMappingOwner =
        FixtureMappingOwner::new(NonZeroU64::MIN, evidence()).with_pair_probe(pair_observer(&pair));
    let reissue = move |issuer: &FixtureMappingOwner| {
        assert_eq!(issuer.replace(None), Ok(()));
        assert_eq!(issuer.replace(Some(evidence())), Ok(()));
    };
    let mut hooks: Hooks = Hooks::none();
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mapping: Arc<FixtureMappingOwner> = match when {
        ReissueAt::Retirement => {
            let original: Arc<FixtureMappingOwner> = Arc::new(owner);
            let replaced: Arc<FixtureMappingOwner> = Arc::clone(&original);
            hooks.before_retire = Some(Box::new(move || reissue(&replaced)));
            original
        }
        ReissueAt::SecondReceipt => {
            let count: Arc<AtomicUsize> = Arc::clone(&visits);
            Arc::new(
                owner.with_before_receipt(move |issuer: &FixtureMappingOwner| {
                    if count.fetch_add(1, Ordering::AcqRel) == 1 {
                        reissue(issuer);
                    }
                }),
            )
        }
    };
    let acquire = |peer: &PairLoopbackPeer, hooks: Hooks| {
        receive_originals(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer,
                sends_nak: false,
                evidence: ReceivingEvidence::Mapping(&mapping),
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks,
                gate_control: None,
            },
        )
    };
    let (old, old_originals): (ManagedProtectedReport, OriginalJoinedFacts) =
        acquire(&first, hooks)?;
    let delay: Option<Duration> = original_reissue_delay(&old, expected_first)?;
    assert_eq!(pair.get(), None);
    if matches!(when, ReissueAt::SecondReceipt) {
        assert_eq!(visits.load(Ordering::Acquire), 2);
    }
    let (new, new_originals): (ManagedProtectedReport, OriginalJoinedFacts) =
        acquire(&fresh, Hooks::none())?;
    assert_admissions(&new, ProtectedReceiptAdmission::FixtureHandoff)?;
    assert_eq!(pair.get(), Some(&ProtectedReceiptAdmission::FixtureHandoff));
    if matches!(when, ReissueAt::SecondReceipt) {
        assert_eq!(visits.load(Ordering::Acquire), 4);
    }
    assert_eq!(original_reissue_delay(&old, expected_first)?, delay);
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
    assert!(!old_first.same_ke_association(new_first));
    assert!(!old_first.same_exchange(new_first));
    assert!(old_first.committed_at() <= new_first.committed_at());
    Ok(())
}

/// Reissue before both decisions and between them. Only fresh receipts
/// can form a pair under the new lease.
/// # Errors
/// Preserve the first missing or refused controlled observation.
#[test]
fn managed_joined_receiving_requires_new_receipts_after_mapping_reissue() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    check_mapping_reissue(
        &SLOTS[0],
        &ADMISSIONS[0],
        ReissueAt::Retirement,
        ProtectedReceiptAdmission::MappingWithdrawn,
    )?;
    check_mapping_reissue(
        &SLOTS[1],
        &ADMISSIONS[1],
        ReissueAt::SecondReceipt,
        ProtectedReceiptAdmission::FixtureHandoff,
    )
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
    /// The joined reading is one nanosecond before mapping expiry.
    BeforeMappingExpiry,
    /// The joined reading is exactly at mapping expiry, with the job still live.
    AtMappingExpiry,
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
    let expiry_case: bool = matches!(
        fault,
        ReceivingFault::BeforeMappingExpiry | ReceivingFault::AtMappingExpiry
    );
    let mapping_end: Instant = if expiry_case {
        cutoff
            .checked_sub(Duration::from_secs(1))
            .ok_or(Failure::Deadline)?
    } else if matches!(fault, ReceivingFault::Validity) {
        cutoff
            .checked_add(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?
    } else {
        cutoff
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
    let (receiving_at, expected): (Option<Instant>, ProtectedReceiptAdmission) =
        expected_receiving_outcome(fault, mapping_end, cutoff)?;
    let revision: NonZeroU64 = if matches!(fault, ReceivingFault::Exhausted) {
        NonZeroU64::MAX
    } else {
        NonZeroU64::MIN
    };
    let mapping: Arc<FixtureMappingOwner> = Arc::new(FixtureMappingOwner::new(
        revision,
        FixtureMapping::new(
            mapping_source,
            mapping_start..mapping_end,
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
    let (report, originals): (ManagedProtectedReport, OriginalJoinedFacts) = receive_originals(
        &authority,
        admission,
        ReceivingCase {
            worker: &worker,
            power: &power,
            peer: &peer,
            sends_nak: false,
            evidence: ReceivingEvidence::Mapping(&mapping),
            cutoff,
            receiving_at: receiving_at.map(|at: Instant| [at; 2]),
            foreign_context,
            hooks,
            gate_control: None,
        },
    )?;
    if expiry_case {
        let observed: Instant = receiving_at.ok_or(Failure::Control)?;
        assert_originals_within_earlier_mapping(
            &originals,
            mapping_start..mapping_end,
            observed,
            cutoff,
        );
    }
    assert_admissions(&report, expected)
}

/// Select the fixture clock observation and independent receiving expectation.
/// # Errors
/// Refuse a case whose cutoff cannot represent the intended neighboring observation.
fn expected_receiving_outcome(
    fault: ReceivingFault,
    mapping_end: Instant,
    cutoff: Instant,
) -> Result<(Option<Instant>, ProtectedReceiptAdmission), Failure> {
    let age_read: Instant = cutoff
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    Ok(match fault {
        ReceivingFault::Foreign => (None, ProtectedReceiptAdmission::ForeignMapping),
        ReceivingFault::ForeignInvocation | ReceivingFault::ForeignSourceContext => {
            (None, ProtectedReceiptAdmission::ForeignReceipt)
        }
        ReceivingFault::Validity => (None, ProtectedReceiptAdmission::MappingValidity),
        ReceivingFault::BeforeMappingExpiry => (
            Some(
                mapping_end
                    .checked_sub(Duration::from_nanos(1))
                    .ok_or(Failure::Deadline)?,
            ),
            ProtectedReceiptAdmission::FixtureHandoff,
        ),
        ReceivingFault::AtMappingExpiry => (
            Some(mapping_end),
            ProtectedReceiptAdmission::MappingValidity,
        ),
        ReceivingFault::Uncertainty => (None, ProtectedReceiptAdmission::MappingUncertainty),
        ReceivingFault::Late => (Some(cutoff), ProtectedReceiptAdmission::Deadline),
        ReceivingFault::Age => (Some(age_read), ProtectedReceiptAdmission::ReceiptAge),
        ReceivingFault::Exhausted => (None, ProtectedReceiptAdmission::MappingWithdrawn),
        ReceivingFault::Healthy => (None, ProtectedReceiptAdmission::FixtureHandoff),
    })
}

/// Check that mapping expiry is the only timing fault in these two joined cases.
/// # Panics
/// Fail if the job had expired or all original captures and commits cannot fit.
fn assert_originals_within_earlier_mapping(
    originals: &OriginalJoinedFacts,
    mapping: std::ops::Range<Instant>,
    observed: Instant,
    cutoff: Instant,
) {
    assert!(observed < cutoff, "the enclosing job must still be live");
    for original in &originals.histories {
        let history: &ProtectedHistory = original.history();
        assert!(
            history.committed_at() < mapping.end && history.committed_at() <= observed,
            "the original commit must be valid and precede the handoff"
        );
        for capture in history.captures() {
            assert!(
                mapping.start <= capture.monotonic() && capture.monotonic_after() < mapping.end,
                "the original brackets must fit the earlier mapping"
            );
        }
    }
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
        | ReceivingFault::BeforeMappingExpiry
        | ReceivingFault::AtMappingExpiry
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
    Ok(Some(
        foreign.managed_receiving(None).ok_or(Failure::Control)?,
    ))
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
            start..cutoff,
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

/// Distinguish mapping expiry from the enclosing acquisition cutoff after an ordinary join.
/// # Errors
/// Preserve genuine worker and peer failures before checking the fixture dispositions.
#[test]
fn managed_joined_receiving_requires_current_mapping_before_job_cutoff() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static ADMISSIONS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let cases: [ReceivingFault; 2] = [
        ReceivingFault::BeforeMappingExpiry,
        ReceivingFault::AtMappingExpiry,
    ];
    for ((fault, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_receiving_fault(fault, slot, admission)?;
    }
    Ok(())
}

/// Controlled timing input used beside the original authenticated rollover replies.
#[derive(Clone, Copy)]
enum RolloverAdmission {
    /// Checked modeled native spans with no mapping.
    WithoutMapping,
    /// A controlled leap lease whose independent window admits the era boundary.
    LeapLease,
}

/// Drive a real joined pair and verify the refusal beside an original nonzero neighbor.
/// # Errors
/// Preserve fixture setup, exchange or join failures.
/// # Panics
/// Fail on changed authenticated facts, work, or admission of a missing peer timestamp.
fn check_joined_rollover_receipts(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    input: RolloverAdmission,
    first_reply: &'static [u8],
    first_times: [u64; 2],
) -> Result<(), Failure> {
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    peer.expected = authority
        .replace_source_scale(&peer.expected, SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: PowerTarget = PowerTarget::new();
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let owner: Arc<FixtureMappingOwner>;
    let (evidence, expected): (ReceivingEvidence<'_>, ProtectedReceiptAdmission) = match input {
        RolloverAdmission::WithoutMapping => (
            ordered_native_evidence(),
            ProtectedReceiptAdmission::MappingUnavailable,
        ),
        RolloverAdmission::LeapLease => {
            let mapping: FixtureMapping = FixtureMapping::new(
                peer.expected.clone(),
                start..cutoff,
                UNCERTAINTY_LIMIT,
                UNCERTAINTY_LIMIT,
                WINDOW,
            )
            .with_leap(rollover_leap_evidence()?);
            owner = Arc::new(FixtureMappingOwner::new(NonZeroU64::MIN, mapping));
            (
                ReceivingEvidence::Mapping(&owner),
                ProtectedReceiptAdmission::FixtureLeapCompatible(
                    crate::ProtectedLeapWarning::Silent,
                    time_domain::LeapEventKnowledge::NoEvents,
                ),
            )
        }
    };
    let (report, _): (ManagedProtectedReport, OriginalJoinedFacts) =
        receive_originals_with_replies(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer: &peer,
                sends_nak: false,
                evidence,
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
            Some([first_reply, ROLLOVER_TERMINAL]),
            None,
        )?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(successor): &ManagedProtectedTerminal =
        report.terminal()
    else {
        return Err(Failure::Control);
    };
    super::assert_peer_timestamps(first, first_times);
    super::assert_peer_timestamps(successor, [3, 4]);
    assert_eq!(
        first.admission(),
        ProtectedReceiptAdmission::PeerTimestampUnavailable
    );
    assert_eq!(successor.admission(), expected);
    if matches!(input, RolloverAdmission::WithoutMapping) {
        assert_eq!(report.native_capture_pair(), Some(Ok(())));
    }
    Ok(())
}

/// Cover the exact era rollover and the adjacent peer fractions in a no-event calendar.
/// # Errors
/// Preserve unsupported controlled calendar and window inputs.
fn rollover_leap_evidence() -> Result<FixtureLeap, Failure> {
    const ROLLOVER: u64 = 1_u64 << 32;
    let first: i128 = i128::from(ROLLOVER) << 32;
    let window: EraWindow = EraWindow::new(first, first + 4).map_err(|_| Failure::Control)?;
    let scope: LeapDateScope = LeapDateScope::new(window).map_err(|_| Failure::Control)?;
    let knowledge: LeapKnowledge<'_> = LeapKnowledge::new(
        &[(2_272_060_800, 10)],
        LeapHistoryBefore::new(ROLLOVER + 86_400).map_err(|_| Failure::Control)?,
        None,
        None,
        LeapDataIdentity::new(1, [1; 32], [2; 32]).map_err(|_| Failure::Control)?,
    )
    .map_err(|_| Failure::Control)?;
    let calendar: time_core::leap::LeapContext<'_> =
        time_core::leap::LeapContext::new(knowledge, window, scope)
            .map_err(|_| Failure::Control)?;
    FixtureLeap::new(&calendar, window, None).map_err(|_| Failure::Control)
}

/// Both required peer stamps must be present even when no measurement is available.
/// # Errors
/// Preserve the first genuine setup, acquisition, or receiving fixture failure.
#[test]
fn managed_joined_receiving_refuses_unspecified_peer_timestamps() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static ADMISSIONS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let cases: [(&[u8], [u64; 2]); 3] = [
        (ROLLOVER_T2_ZERO, [0, 2]),
        (ROLLOVER_T3_ZERO, [1, 0]),
        (ROLLOVER_BOTH_ZERO, [0, 0]),
    ];
    for ((slot, admission), (reply, times)) in SLOTS.iter().zip(&ADMISSIONS).zip(cases) {
        check_joined_rollover_receipts(
            slot,
            admission,
            RolloverAdmission::WithoutMapping,
            reply,
            times,
        )?;
    }
    Ok(())
}

/// A controlled leap window containing the rollover cannot supply a missing wire timestamp.
/// # Errors
/// Preserve original setup, acquisition or receiving fixture failure.
#[test]
fn managed_joined_leap_lease_does_not_admit_the_wire_zero_sentinel() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_joined_rollover_receipts(
        &SLOT,
        &ADMISSION,
        RolloverAdmission::LeapLease,
        ROLLOVER_T2_ZERO,
        [0, 2],
    )
}

/// Independently selected event coverage for December 31, 2016.
#[derive(Clone, Copy)]
enum ClaimCalendar {
    /// The reviewed release ledger, including the actual 2017 transition.
    Bundled,
    /// The recorded insertion at the end of the UTC day.
    Positive,
    /// Recorded insertion plus a synthetic event at the start of that month.
    PositiveWithEarlierEvent,
    /// A synthetic deletion at the same boundary.
    Negative,
    /// Coverage confirms absence at the end of the day.
    CoveredNoEvent,
    /// Coverage includes the short exchange and ends before the claim day's end.
    CoveredExchangeOnly,
    /// Coverage ends before the peer's date.
    Uncovered,
}

/// Control the full-exchange and claim intervals independently of the wire replies.
#[derive(Clone, Copy)]
enum ClaimExtent {
    /// A short interval around noon, far from midnight.
    Noon,
    /// The same noon claim with the whole exchange ending one Q32 tick before midnight.
    BeforeMidnight,
    /// The earliest possible exchange instant is before midnight and the latest equals it.
    Crossing,
    /// The short exchange ends exactly at the start of an independently supplied guard.
    GuardTouch,
    /// The short exchange begins exactly at the end of a supplied guard.
    GuardEndTouch,
    /// An independently supplied guard starts one tick after the short exchange.
    GuardGap,
    /// The narrow claim includes the terminal transmit tick only.
    PeerMismatch,
    /// The first peer receive tick lies outside, while its transmit tick is covered.
    PeerReceiveOutside,
    /// The full possible span starts at the exact earlier known event.
    EventAtEarlierEdge,
    /// The independent claim interval spans two possible UTC days, with no event between.
    AmbiguousDay,
    /// The receiving clock is observed at the original exclusive cutoff.
    AtCutoff,
}

/// One Q32 second in the independent UTC fixture coordinates.
const CLAIM_SECOND: i128 = 4_294_967_296;
/// Literal UTC noon for both independent peer replies.
const CLAIM_NOON: i128 = 0xdc12_1c40_0000_0000;
/// The next UTC midnight, in NTP-epoch whole seconds.
const CLAIM_MIDNIGHT: u64 = 3_692_217_600;
/// The first instant after the claim day, in Q32 ticks.
const CLAIM_END: i128 = 0xdc12_c500_0000_0000;
/// December 1, 2016 00:00 UTC in NTP-epoch whole seconds.
const CLAIM_MONTH_START: u64 = CLAIM_MIDNIGHT - 31 * 86_400;

/// Load the checked release ledger or construct the selected synthetic calendar.
/// # Errors
/// Refuse invalid inputs without substituting another calendar.
fn claim_knowledge(calendar: ClaimCalendar) -> Result<LeapKnowledge<'static>, Failure> {
    const BASELINE: (u64, i32) = (2_272_060_800, 10);
    const POSITIVE: [(u64, i32); 2] = [BASELINE, (CLAIM_MIDNIGHT, 11)];
    const EARLIER: [(u64, i32); 3] = [BASELINE, (CLAIM_MONTH_START, 11), (CLAIM_MIDNIGHT, 12)];
    const NEGATIVE: [(u64, i32); 2] = [BASELINE, (CLAIM_MIDNIGHT, 9)];
    const EMPTY: [(u64, i32); 1] = [BASELINE];
    let (records, covered_before): (&'static [(u64, i32)], u64) = match calendar {
        ClaimCalendar::Bundled => {
            return time_domain::bundled_leap_knowledge().map_err(|_| Failure::Control);
        }
        ClaimCalendar::Positive => (&POSITIVE, CLAIM_MIDNIGHT + 2),
        ClaimCalendar::PositiveWithEarlierEvent => (&EARLIER, CLAIM_MIDNIGHT + 2),
        ClaimCalendar::Negative => (&NEGATIVE, CLAIM_MIDNIGHT + 2),
        ClaimCalendar::CoveredNoEvent => (&EMPTY, CLAIM_MIDNIGHT + 2),
        ClaimCalendar::CoveredExchangeOnly => (&EMPTY, CLAIM_MIDNIGHT - 43_198),
        ClaimCalendar::Uncovered => (&EMPTY, CLAIM_MIDNIGHT - 86_400),
    };
    LeapKnowledge::new(
        records,
        LeapHistoryBefore::new(covered_before).map_err(|_| Failure::Control)?,
        None,
        None,
        LeapDataIdentity::new(1, [1; 32], [2; 32]).map_err(|_| Failure::Control)?,
    )
    .map_err(|_| Failure::Control)
}

/// Bind the selected calendar and original UTC support intervals to one lease.
/// # Errors
/// Preserve any invalid fixture construction as a control failure.
/// # Panics
/// Fail if a synthetic calendar replaces the pinned source or the midnight edge moves.
fn claim_evidence(calendar: ClaimCalendar, extent: ClaimExtent) -> Result<FixtureLeap, Failure> {
    let knowledge: LeapKnowledge<'_> = claim_knowledge(calendar)?;
    let window = |first: i128, last: i128| -> Result<EraWindow, Failure> {
        EraWindow::new(first, last).map_err(|_| Failure::Control)
    };
    let mut claim_first: i128 = CLAIM_NOON + 2;
    let mut span_first: i128 = CLAIM_NOON - CLAIM_SECOND;
    let mut span_last: i128 = CLAIM_NOON + CLAIM_SECOND;
    let mut guard: Option<EraWindow> = None;
    match extent {
        ClaimExtent::Noon | ClaimExtent::AtCutoff => (),
        ClaimExtent::BeforeMidnight => span_last = CLAIM_END - 1,
        ClaimExtent::Crossing => span_last = CLAIM_END,
        ClaimExtent::GuardTouch => guard = Some(window(span_last, CLAIM_END + CLAIM_SECOND)?),
        ClaimExtent::GuardEndTouch => guard = Some(window(span_first - CLAIM_SECOND, span_first)?),
        ClaimExtent::GuardGap => guard = Some(window(span_last + 1, CLAIM_END + CLAIM_SECOND)?),
        ClaimExtent::PeerMismatch => claim_first = CLAIM_NOON + 4,
        ClaimExtent::PeerReceiveOutside => span_first = CLAIM_NOON + 2,
        ClaimExtent::EventAtEarlierEdge => span_first = CLAIM_END - (31 * 86_400 * CLAIM_SECOND),
        ClaimExtent::AmbiguousDay => {
            claim_first = CLAIM_NOON - (86_400 * CLAIM_SECOND);
            span_first = claim_first;
        }
    }
    let exchange: EraWindow = window(span_first, span_last)?;
    let claim_time: EraWindow = window(claim_first, CLAIM_NOON + 4)?;
    let scope: LeapDateScope = LeapDateScope::new(exchange).map_err(|_| Failure::Control)?;
    if matches!(calendar, ClaimCalendar::Bundled) {
        // SHA-256 of tools/leap-data/inputs/iana-2026f-leap-seconds.list.
        const SOURCE: [u8; 32] = [
            0xdb, 0x5a, 0x89, 0x5f, 0x16, 0x85, 0x3b, 0x03, 0xbf, 0xc8, 0x65, 0xe8, 0xd6, 0x8f,
            0x9f, 0xc8, 0x71, 0x0e, 0xf1, 0x74, 0x0e, 0x34, 0x00, 0xc7, 0x01, 0xcd, 0x46, 0xa5,
            0xbb, 0xbc, 0x34, 0x33,
        ];
        assert_eq!(knowledge.identity().raw_source_sha256(), SOURCE);
        assert!(knowledge.records().contains(&(3_692_217_600, 37)));
        let midnight: i128 = i128::from(CLAIM_MIDNIGHT) * CLAIM_SECOND;
        let noon: i128 = midnight - 43_200 * CLAIM_SECOND;
        let expected_end: i128 = match extent {
            ClaimExtent::Noon => noon + CLAIM_SECOND,
            ClaimExtent::BeforeMidnight => midnight - 1,
            ClaimExtent::Crossing => midnight,
            _ => return Err(Failure::Control),
        };
        assert_eq!(claim_time.earliest().ticks(), noon + 2);
        assert_eq!(claim_time.latest().ticks(), noon + 4);
        assert_eq!(exchange.earliest().ticks(), noon - CLAIM_SECOND);
        assert_eq!(exchange.latest().ticks(), expected_end);
        assert!(guard.is_none());
    }
    let calendar: time_core::leap::LeapContext<'_> =
        time_core::leap::LeapContext::new(knowledge, exchange, scope)
            .map_err(|_| Failure::Control)?;
    FixtureLeap::new(&calendar, claim_time, guard).map_err(|_| Failure::Control)
}

/// Inputs and independently expected results for one genuine joined case.
type ClaimReceivingCase = (
    ClaimCalendar,
    ClaimExtent,
    SourceScale,
    u8,
    [ProtectedReceiptAdmission; 2],
);

/// Submit two genuine protected exchanges to one original calendar-bearing lease.
/// # Errors
/// Preserve source, fixture, transport, retirement and readback errors.
fn check_joined_leap_claim(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    (calendar, extent, scale, first_li, expected): ClaimReceivingCase,
) -> Result<(), Failure> {
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let mut peer: PairLoopbackPeer = pair_loopback_peer(&mut authority, 0)?;
    peer.expected = authority
        .replace_source_scale(&peer.expected, scale)
        .map_err(Failure::SourcePolicy)?;
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let power: PowerTarget = PowerTarget::new();
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let lease: FixtureMapping = FixtureMapping::new(
        peer.expected.clone(),
        start..cutoff,
        UNCERTAINTY_LIMIT,
        UNCERTAINTY_LIMIT,
        WINDOW,
    )
    .with_leap(claim_evidence(calendar, extent)?);
    let mapping: Arc<FixtureMappingOwner> =
        Arc::new(FixtureMappingOwner::new(NonZeroU64::MIN, lease));
    let first_reply: &[u8] = match first_li {
        0 => LOOPBACK_FIRST_QUALITY_REPLY_CLAIM_LI0,
        1 => LOOPBACK_FIRST_QUALITY_REPLY_CLAIM_LI1,
        _ => return Err(Failure::Control),
    };
    let (report, _): (ManagedProtectedReport, OriginalJoinedFacts) =
        receive_originals_with_replies(
            &authority,
            admission,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer: &peer,
                sends_nak: false,
                evidence: ReceivingEvidence::Mapping(&mapping),
                cutoff,
                receiving_at: matches!(extent, ClaimExtent::AtCutoff).then_some([cutoff; 2]),
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: None,
            },
            Some([first_reply, LOOPBACK_SUCCESSOR_QUALITY_REPLY_CLAIM_LI2]),
            None,
        )?;
    assert_joined_claim_observations(&report, first_li, scale, expected)
}

/// Compare both original peer claims, scale and wire values through the report.
/// # Errors
/// Refuse a missing first or a nonordinary successor.
/// # Panics
/// Fail on swapped history, changed wire facts or an incorrect calendar decision.
fn assert_joined_claim_observations(
    report: &ManagedProtectedReport,
    first_li: u8,
    scale: SourceScale,
    expected: [ProtectedReceiptAdmission; 2],
) -> Result<(), Failure> {
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!([first.admission(), terminal.admission()], expected);
    assert_eq!(
        [first.leap_indicator(), terminal.leap_indicator()],
        [first_li, 2]
    );
    for (receipt, wire) in [
        (first, [0xdc12_1c40_0000_0001, 0xdc12_1c40_0000_0002]),
        (terminal, [0xdc12_1c40_0000_0003, 0xdc12_1c40_0000_0004]),
    ] {
        assert_eq!(receipt.configuration().declared_scale(), scale);
        assert_eq!(
            receipt
                .peer_timestamps()
                .map(|stamp: ntp_wire::NtpTimestamp| stamp.bits()),
            wire
        );
    }
    Ok(())
}

/// Exercise the leap checks through the actual joined originals, including healthy neighbors.
/// # Errors
/// Preserve the first fixture, transport, retirement or receiving refusal.
#[test]
fn managed_joined_receiving_checks_leap_claims_and_full_exchange() -> Result<(), Failure> {
    use ClaimCalendar::{CoveredNoEvent, Negative, Positive, Uncovered};
    use ClaimExtent::{AmbiguousDay, AtCutoff, Crossing, GuardTouch, Noon, PeerMismatch};
    use ProtectedReceiptAdmission::{
        Deadline, FixtureLeapAmbiguousDay, FixtureLeapClaimRefused, FixtureLeapCompatible,
        FixtureLeapCrossing, FixtureLeapGuard, FixtureLeapPeerTime, SourceScaleSmeared,
        SourceScaleUnknown,
    };
    use SourceScale::{Smeared, Unknown, UnsmearedUtc};
    use time_domain::LeapEventKnowledge;

    use crate::ProtectedLeapWarning::{Corroborated, Silent, Uncovered as UncoveredWarning};

    static SLOTS: [WorkerSlot; 13] = [const { WorkerSlot::new() }; 13];
    static ADMISSIONS: [ProcessAdmission; 13] = [const { ProcessAdmission::new() }; 13];
    static CUTOFF_SLOT: WorkerSlot = WorkerSlot::new();
    static CUTOFF_ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let verified: ProtectedReceiptAdmission =
        FixtureLeapCompatible(Corroborated, LeapEventKnowledge::NoEvents);
    let silent: ProtectedReceiptAdmission =
        FixtureLeapCompatible(Silent, LeapEventKnowledge::NoEvents);
    let uncertain: ProtectedReceiptAdmission =
        FixtureLeapCompatible(UncoveredWarning, LeapEventKnowledge::Unknown);
    let cases: [ClaimReceivingCase; 13] = [
        (
            Positive,
            Noon,
            UnsmearedUtc,
            1,
            [verified, FixtureLeapClaimRefused],
        ),
        (
            Negative,
            Noon,
            UnsmearedUtc,
            1,
            [FixtureLeapClaimRefused, verified],
        ),
        (
            Positive,
            Noon,
            UnsmearedUtc,
            0,
            [silent, FixtureLeapClaimRefused],
        ),
        (Negative, Noon, UnsmearedUtc, 0, [silent, verified]),
        (
            CoveredNoEvent,
            Noon,
            UnsmearedUtc,
            0,
            [silent, FixtureLeapClaimRefused],
        ),
        (Uncovered, Noon, UnsmearedUtc, 1, [uncertain; 2]),
        (Positive, Noon, Unknown, 1, [SourceScaleUnknown; 2]),
        (Positive, Noon, Smeared, 1, [SourceScaleSmeared; 2]),
        (
            Positive,
            Crossing,
            UnsmearedUtc,
            1,
            [FixtureLeapCrossing; 2],
        ),
        (
            Uncovered,
            Crossing,
            UnsmearedUtc,
            1,
            [FixtureLeapCrossing; 2],
        ),
        (Positive, GuardTouch, UnsmearedUtc, 1, [FixtureLeapGuard; 2]),
        (
            Positive,
            PeerMismatch,
            UnsmearedUtc,
            1,
            [FixtureLeapPeerTime, FixtureLeapClaimRefused],
        ),
        (
            CoveredNoEvent,
            AmbiguousDay,
            UnsmearedUtc,
            1,
            [FixtureLeapAmbiguousDay; 2],
        ),
    ];
    for ((case, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_joined_leap_claim(slot, admission, case)?;
    }
    check_joined_leap_claim(
        &CUTOFF_SLOT,
        &CUTOFF_ADMISSION,
        (Positive, AtCutoff, UnsmearedUtc, 1, [Deadline; 2]),
    )
}

/// Compare the sealed noon claims against the bundled 2016 insertion.
/// Keep both original receipt identities and work debits through each joined decision.
/// # Errors
/// Preserve fixture, transport, retirement and actual receiving failures.
/// # Panics
/// Fail on a changed source, claim, exchange boundary, debit or receiving decision.
#[test]
fn managed_joined_receiving_checks_bundled_leap_claims_at_midnight() -> Result<(), Failure> {
    use ClaimCalendar::Bundled;
    use ClaimExtent::{BeforeMidnight, Crossing, Noon};
    use ProtectedReceiptAdmission::{
        FixtureLeapClaimRefused, FixtureLeapCompatible, FixtureLeapCrossing,
    };
    use SourceScale::UnsmearedUtc;
    use time_domain::LeapEventKnowledge;

    use crate::ProtectedLeapWarning::{Corroborated, Silent};

    const COUNT: usize = 6;
    static SLOTS: [WorkerSlot; COUNT] = [const { WorkerSlot::new() }; COUNT];
    static ADMISSIONS: [ProcessAdmission; COUNT] = [const { ProcessAdmission::new() }; COUNT];
    // The reviewed ledger advances from 36 to 37. The successor always claims deletion.
    let insertion: [ProtectedReceiptAdmission; 2] = [
        FixtureLeapCompatible(Corroborated, LeapEventKnowledge::NoEvents),
        FixtureLeapClaimRefused,
    ];
    let silence: [ProtectedReceiptAdmission; 2] = [
        FixtureLeapCompatible(Silent, LeapEventKnowledge::NoEvents),
        FixtureLeapClaimRefused,
    ];
    let cases: [ClaimReceivingCase; COUNT] = [
        (Bundled, Noon, UnsmearedUtc, 1, insertion),
        (Bundled, Noon, UnsmearedUtc, 0, silence),
        (Bundled, BeforeMidnight, UnsmearedUtc, 1, insertion),
        (Bundled, BeforeMidnight, UnsmearedUtc, 0, silence),
        (Bundled, Crossing, UnsmearedUtc, 1, [FixtureLeapCrossing; 2]),
        (Bundled, Crossing, UnsmearedUtc, 0, [FixtureLeapCrossing; 2]),
    ];
    for ((case, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_joined_leap_claim(slot, admission, case)?;
    }
    Ok(())
}

/// Retire the original calendar lease between joined capture and consumption.
/// Only new acquisitions may use the replacement ending one tick before midnight.
/// # Errors
/// Preserve source, calendar, peer, worker and joined receiving failures.
/// # Panics
/// Fail on a reused lease, substituted history, lost charge or changed claim decision.
#[test]
fn managed_joined_calendar_requires_fresh_receipts_after_withdrawal() -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{
        FixtureLeapClaimRefused, FixtureLeapCompatible, MappingWithdrawn,
    };
    use SourceScale::UnsmearedUtc;
    use time_domain::LeapEventKnowledge;

    use crate::ProtectedLeapWarning::Corroborated;

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let power: PowerTarget = PowerTarget::new();
    let mut authority: SourcePolicyAuthority = pair_loopback_authority()?;
    let [mut first, mut fresh]: [PairLoopbackPeer; 2] =
        pair_loopback_peers(&mut authority, PairConfigurations::Shared)?;
    first.expected = authority
        .replace_source_scale(&first.expected, UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    fresh.expected = first.expected.clone();
    let source: crate::SourceHandle = authority.source(0).map_err(Failure::SourcePolicy)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start.checked_add(WINDOW).ok_or(Failure::Deadline)?;
    let calendar = |extent: ClaimExtent| -> Result<FixtureMapping, Failure> {
        Ok(FixtureMapping::new(
            first.expected.clone(),
            start..cutoff,
            UNCERTAINTY_LIMIT,
            UNCERTAINTY_LIMIT,
            WINDOW,
        )
        .with_leap(claim_evidence(ClaimCalendar::Bundled, extent)?))
    };
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let probe: Arc<AtomicUsize> = Arc::clone(&visits);
    let mapping: Arc<FixtureMappingOwner> = Arc::new(
        FixtureMappingOwner::new(NonZeroU64::MIN, calendar(ClaimExtent::Crossing)?)
            .with_receiving_probe(move || {
                assert!(probe.fetch_add(1, Ordering::AcqRel) < 4);
            }),
    );
    let acquire = |peer: &PairLoopbackPeer,
                   control: ReceivingGateControl|
     -> Result<(ManagedProtectedReport, OriginalJoinedFacts), Failure> {
        receive_originals_with_replies(
            &authority,
            &ADMISSION,
            ReceivingCase {
                worker: &worker,
                power: &power,
                peer,
                sends_nak: false,
                evidence: ReceivingEvidence::Mapping(&mapping),
                cutoff,
                receiving_at: None,
                foreign_context: None,
                hooks: Hooks::none(),
                gate_control: Some(control),
            },
            Some([
                LOOPBACK_FIRST_QUALITY_REPLY_CLAIM_LI1,
                LOOPBACK_SUCCESSOR_QUALITY_REPLY_CLAIM_LI2,
            ]),
            None,
        )
    };
    let reissue: ReceivingGateControl = ReceivingGateControl::ReissueCalendar {
        owner: Arc::clone(&mapping),
        replacement: Box::new(calendar(ClaimExtent::BeforeMidnight)?),
        visits: Arc::clone(&visits),
    };
    let (old, original): (ManagedProtectedReport, OriginalJoinedFacts) = acquire(&first, reissue)?;
    assert_eq!(visits.load(Ordering::Acquire), 2);
    assert_joined_claim_observations(&old, 1, UnsmearedUtc, [MappingWithdrawn; 2])?;
    let saved: crate::SourcePolicySnapshot = source
        .policy_snapshot(first.remote)
        .map_err(Failure::SourcePolicy)?;
    let observe: ReceivingGateControl = ReceivingGateControl::Observe(Arc::new(OnceLock::new()));
    let (new, current): (ManagedProtectedReport, OriginalJoinedFacts) = acquire(&fresh, observe)?;
    assert_eq!(visits.load(Ordering::Acquire), 4);
    // The ledger advances from 36 to 37. The two new claims have opposite signs.
    let insertion: ProtectedReceiptAdmission =
        FixtureLeapCompatible(Corroborated, LeapEventKnowledge::NoEvents);
    assert_joined_claim_observations(&new, 1, UnsmearedUtc, [insertion, FixtureLeapClaimRefused])?;
    assert_joined_claim_observations(&old, 1, UnsmearedUtc, [MappingWithdrawn; 2])?;
    let retained: crate::SourcePolicySnapshot = source
        .policy_snapshot(first.remote)
        .map_err(Failure::SourcePolicy)?;
    assert_retained_restriction(saved.endpoint(), retained.endpoint());
    assert_calendar_jobs((&old, &original), (&new, &current), start..cutoff)
}

/// Recheck both histories after the fresh job while the one original window is live.
/// # Errors
/// Refuse absent or nonordinary receipts from either job.
/// # Panics
/// Fail if a charge, identity, capture, age origin or original cutoff changes.
fn assert_calendar_jobs(
    (old, original): (&ManagedProtectedReport, &OriginalJoinedFacts),
    (new, current): (&ManagedProtectedReport, &OriginalJoinedFacts),
    window: std::ops::Range<Instant>,
) -> Result<(), Failure> {
    let observed: Instant = Instant::now();
    for (report, facts) in [(old, original), (new, current)] {
        facts.assert_report(report)?;
        assert_originals_within_earlier_mapping(facts, window.clone(), observed, window.end);
        for history in &facts.histories {
            let accepted: Instant = history.history().receipt().accepted_at();
            assert!(window.contains(&accepted));
            assert!(
                observed
                    .checked_duration_since(accepted)
                    .is_some_and(|age: Duration| age < WINDOW)
            );
        }
    }
    let ManagedProtectedTerminal::Ordinary(last) = old.terminal() else {
        return Err(Failure::Control);
    };
    let first: &ManagedProtectedReceipt = new.first().ok_or(Failure::Control)?;
    assert!(
        last.configuration()
            .same_configuration(first.configuration())
    );
    assert!(!last.same_invocation(first));
    assert!(!last.same_ke_association(first));
    assert!(!last.same_exchange(first));
    assert!(last.committed_at() <= first.received_at());
    Ok(())
}

/// Differentiate a peer receive-only mismatch and the two exact calendar edges.
/// # Errors
/// Preserve fixture, transport, retirement and actual receiving failures.
#[test]
fn managed_joined_receiving_checks_leap_peer_and_guard_endpoints() -> Result<(), Failure> {
    use ClaimCalendar::{CoveredExchangeOnly, Positive, PositiveWithEarlierEvent};
    use ClaimExtent::{EventAtEarlierEdge, GuardEndTouch, GuardGap, PeerReceiveOutside};
    use ProtectedReceiptAdmission::{
        FixtureLeapClaimRefused, FixtureLeapCompatible, FixtureLeapGuard, FixtureLeapPeerTime,
    };
    use SourceScale::UnsmearedUtc;
    use time_domain::LeapEventKnowledge;

    use crate::ProtectedLeapWarning::Uncovered;

    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static ADMISSIONS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    let cases: [ClaimReceivingCase; 4] = [
        (
            CoveredExchangeOnly,
            GuardGap,
            UnsmearedUtc,
            1,
            [FixtureLeapCompatible(Uncovered, LeapEventKnowledge::NoEvents); 2],
        ),
        (
            Positive,
            PeerReceiveOutside,
            UnsmearedUtc,
            1,
            [FixtureLeapPeerTime, FixtureLeapClaimRefused],
        ),
        (
            Positive,
            GuardEndTouch,
            UnsmearedUtc,
            1,
            [FixtureLeapGuard; 2],
        ),
        (
            PositiveWithEarlierEvent,
            EventAtEarlierEdge,
            UnsmearedUtc,
            1,
            [FixtureLeapGuard; 2],
        ),
    ];
    for ((case, slot), admission) in cases.into_iter().zip(&SLOTS).zip(&ADMISSIONS) {
        check_joined_leap_claim(slot, admission, case)?;
    }
    Ok(())
}

/// Independently resealed synthetic ordinary reply for the selected leap claim.
const LOOPBACK_FIRST_QUALITY_REPLY_CLAIM_LI0: &[u8] = &[
    0x24, 0x05, 0x00, 0xe9, 0x81, 0x23, 0x45, 0x67, 0xf1, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x01, 0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x02,
    0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x48, 0x00, 0x10, 0x00, 0x30, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0xa9, 0x73, 0x75, 0xb1,
    0xa3, 0xc4, 0x68, 0x0a, 0xca, 0x19, 0xb1, 0xf3, 0x77, 0x37, 0x71, 0x6d, 0xc7, 0x8a, 0x86, 0xf2,
    0x1f, 0xde, 0xa6, 0x43, 0xeb, 0x58, 0xce, 0xfb, 0xa2, 0x0d, 0xdc, 0x1e, 0xc5, 0x21, 0x88, 0x40,
    0xfd, 0x6d, 0xb8, 0x2a, 0xc9, 0xd5, 0x8a, 0x31, 0x6a, 0x02, 0x56, 0xd7,
];

/// Independently resealed synthetic ordinary reply for the selected leap claim.
const LOOPBACK_FIRST_QUALITY_REPLY_CLAIM_LI1: &[u8] = &[
    0x64, 0x05, 0x00, 0xe9, 0x81, 0x23, 0x45, 0x67, 0xf1, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x01, 0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x02,
    0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x48, 0x00, 0x10, 0x00, 0x30, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x8f, 0xc8, 0x73, 0xf0,
    0xb5, 0x28, 0xcd, 0xb7, 0x36, 0xbe, 0x64, 0xd1, 0xe3, 0x92, 0x1d, 0xf2, 0xf9, 0x29, 0xfe, 0xd7,
    0xa9, 0x26, 0xa4, 0xb8, 0xfc, 0x66, 0x15, 0xcb, 0x56, 0x5d, 0x18, 0x22, 0x2d, 0x6f, 0xe7, 0x3f,
    0x0f, 0x0f, 0x90, 0x70, 0xcb, 0x87, 0x7b, 0x4c, 0xc3, 0xf7, 0x2c, 0x0b,
];

/// Independently resealed synthetic ordinary reply for the selected leap claim.
const LOOPBACK_SUCCESSOR_QUALITY_REPLY_CLAIM_LI2: &[u8] = &[
    0xa4, 0x07, 0x00, 0xed, 0xca, 0xfe, 0x43, 0x21, 0xa0, 0xb0, 0x90, 0x80, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
    0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x03, 0xdc, 0x12, 0x1c, 0x40, 0x00, 0x00, 0x00, 0x04,
    0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b,
    0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b,
    0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10, 0x00, 0x20, 0x70, 0x71, 0x72, 0x73,
    0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0xd3, 0xc8, 0xbc, 0xd7,
    0xa0, 0x6d, 0xa2, 0x20, 0x80, 0x76, 0x88, 0xce, 0x2d, 0x12, 0x91, 0x3b, 0x78, 0x59, 0xdd, 0x69,
    0x9e, 0xc3, 0xce, 0x34, 0xcd, 0x18, 0xc7, 0x57, 0x2e, 0x79, 0x6c, 0x0a,
];

/// Authenticated public fixture at the NTP era rollover.
const ROLLOVER_T2_ZERO: &[u8] = &[
    0x24, 0x05, 0x00, 0xe9, 0x81, 0x23, 0x45, 0x67, 0xf1, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
    0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x48, 0x00, 0x10, 0x00, 0x30, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x0f, 0xa1, 0x27, 0x85,
    0x1c, 0x27, 0x78, 0x6f, 0x52, 0x52, 0x66, 0xa7, 0x0f, 0x7f, 0xd8, 0x5b, 0xde, 0xa2, 0x13, 0x13,
    0xac, 0x7b, 0x3f, 0xeb, 0x4a, 0xe5, 0xce, 0x2d, 0x20, 0x75, 0x21, 0xb1, 0x23, 0x5e, 0xf9, 0x4a,
    0x0e, 0xfa, 0xbc, 0xe8, 0x19, 0xb0, 0xec, 0x66, 0xa9, 0xfd, 0x81, 0x54,
];

/// Authenticated public fixture at the NTP era rollover.
const ROLLOVER_T3_ZERO: &[u8] = &[
    0x24, 0x05, 0x00, 0xe9, 0x81, 0x23, 0x45, 0x67, 0xf1, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x48, 0x00, 0x10, 0x00, 0x30, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0xe4, 0x54, 0x37, 0x50,
    0xbb, 0x8b, 0xd3, 0xb5, 0xab, 0x5e, 0x46, 0x0a, 0xa2, 0x0f, 0xb7, 0x96, 0x38, 0x5d, 0x15, 0x1d,
    0xf3, 0xce, 0xd1, 0x12, 0xdc, 0x68, 0x53, 0xcc, 0xd0, 0xa1, 0x17, 0xd0, 0xdd, 0x16, 0xeb, 0xc3,
    0x8b, 0x31, 0xec, 0x72, 0xed, 0x28, 0xab, 0x33, 0xfc, 0xa5, 0x1c, 0x24,
];

/// Authenticated public fixture at the NTP era rollover.
const ROLLOVER_BOTH_ZERO: &[u8] = &[
    0x24, 0x05, 0x00, 0xe9, 0x81, 0x23, 0x45, 0x67, 0xf1, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x01, 0x04, 0x00, 0x24, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x04, 0x04, 0x00, 0x48, 0x00, 0x10, 0x00, 0x30, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x25, 0x89, 0xce, 0xd9,
    0xa8, 0x1a, 0xf4, 0xea, 0x2b, 0x3f, 0x87, 0xbb, 0xb4, 0x71, 0x3e, 0xf9, 0x7a, 0xfa, 0x98, 0x01,
    0x94, 0x7e, 0x9a, 0xa5, 0x0c, 0xac, 0x8b, 0x96, 0xb4, 0x8b, 0x40, 0x71, 0x1e, 0xfb, 0xd0, 0xe0,
    0xf0, 0xca, 0xd1, 0xac, 0xbe, 0xd7, 0x91, 0xe0, 0xca, 0x58, 0x0d, 0x0b,
];

/// Authenticated public fixture at the NTP era rollover.
const ROLLOVER_TERMINAL: &[u8] = &[
    0x24, 0x07, 0x00, 0xed, 0xca, 0xfe, 0x43, 0x21, 0xa0, 0xb0, 0x90, 0x80, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04,
    0x01, 0x04, 0x00, 0x24, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b,
    0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b,
    0x3c, 0x3d, 0x3e, 0x3f, 0x04, 0x04, 0x00, 0x38, 0x00, 0x10, 0x00, 0x20, 0x70, 0x71, 0x72, 0x73,
    0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x54, 0x8e, 0x5c, 0x20,
    0x82, 0xf2, 0x67, 0xad, 0xf2, 0x8a, 0x40, 0x0a, 0x16, 0x06, 0xcd, 0x89, 0x5d, 0x60, 0xd6, 0x94,
    0x13, 0x59, 0x8a, 0x9e, 0x67, 0xee, 0xb2, 0xbd, 0x5e, 0x5f, 0xa2, 0x64,
];
