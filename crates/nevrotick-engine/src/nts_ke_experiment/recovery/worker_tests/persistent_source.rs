// SPDX-License-Identifier: GPL-2.0-only
//! Actual successive joined workers directed at one persistent source history.

use std::net::{SocketAddr, UdpSocket};
use std::num::NonZeroU64;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedSource, FixtureContributor,
    FixtureProjectionTerms,
};
use time_domain::{
    EraWindow, LeapDataIdentity, LeapDateScope, LeapHistoryBefore, LeapKnowledge, MonotonicNs,
};

use super::{
    LoopbackSource, LoopbackSuccessor, PairPeerJoin, WAIT, assert_joined_quality,
    assert_pair_loopback_report, bind_managed_loopback_peer, loopback_quality_assumptions,
    numerics_tests, pair_loopback_config, prepare_loopback_source, spawn_pair_loopback_peer,
    submit_pair_loopback,
};
use crate::nts_ke_experiment::datagram::{ManagedProtectedHistory, ReceivedInvocation};
use crate::nts_ke_experiment::job::{
    CollectError, Hooks, ManagedWorker, Observation, ProtectedRequests, ReceivingOutcome,
    SubmittedJob, Termination, WorkerSlot,
};
use crate::nts_ke_experiment::power_target::{
    ActivePower, ManagedPowerObservation, PowerEvent, PowerTarget,
};
use crate::nts_ke_experiment::receiving::{
    FixtureNativeCapture, HistoryClock, HistoryDeclaration, HistoryMapping, HistoryMappingLease,
    HistoryMappingOwner, ManagedReceivingContext, MappingBounds, ReceiptCalendar, SourceAttempt,
    SourceHistory,
};
use crate::nts_ke_experiment::{
    Config, Failure, InvocationCompletion, ManagedObservedJob, ManagedSuccessorEffect,
    ObservedInvocation, ProcessAdmission, StopDisposition, finish_observing,
    prepare_managed_observed, receive_managed_joined,
};
use crate::{
    ConditionalQuality, DeclaredQualityAssumptions, ExperimentalProfile, ManagedProtectedReceipt,
    ManagedProtectedReport, ManagedProtectedTerminal, ProtectedReceiptAdmission, SoftwareClock,
    SourcePolicyError, SourcePolicySnapshot, SourceScale,
};

const PRECISION: f64 = 1.0 / 256.0;
const SKEW: f64 = 1.0 / 1_048_576.0;
const RECEIVE_LIMIT: Duration = Duration::from_secs(1);
const ACCEPT_LIMIT: Duration = Duration::from_millis(1_500);
const INITIAL_REVISION: u64 = 23;
const CLOCK_GENERATION: u64 = 11;
const PATH_GENERATION: u64 = 17;
const ERA: i128 = 1_i128 << 64;
const PEER_RECEIVE: u64 = 0x4455_6677_8899_aabb;
const PEER_TRANSMIT: u64 = 0x5566_7788_99aa_bbcc;

/// One policy root and its same actual endpoint, reused after each peer and worker join.
struct Fixture {
    installed: LoopbackSource,
    socket: UdpSocket,
    remote: SocketAddr,
    origin_bracket: Range<Instant>,
    mapping_end: Instant,
}

impl Fixture {
    /// Install the source once, recording an independent bracket around history creation.
    /// # Errors
    /// Preserve a missing local peer, configuration or monotonic observation.
    fn new() -> Result<Self, Failure> {
        let (socket, remote): (UdpSocket, SocketAddr) = bind_managed_loopback_peer()?;
        let lower: Instant = Instant::now();
        let installed: LoopbackSource =
            prepare_loopback_source(remote, Some(SourceScale::UnsmearedUtc))?;
        let upper: Instant = Instant::now();
        let mapping_end: Instant = upper
            .checked_add(Duration::from_secs(30))
            .ok_or(Failure::Deadline)?;
        Ok(Self {
            installed,
            socket,
            remote,
            origin_bracket: lower..upper,
            mapping_end,
        })
    }

    /// Wait only until the actual original policy's next allowed send, with a finite bound.
    /// # Errors
    /// Preserve unavailable state and refuse an unexpectedly long floor.
    fn wait_for_floor(&self) -> Result<(), Failure> {
        let snapshot: SourcePolicySnapshot =
            match self.installed.source.policy_snapshot(self.remote) {
                Ok(snapshot) => snapshot,
                Err(SourcePolicyError::UnknownEndpoint) => return Ok(()),
                Err(error) => return Err(Failure::SourcePolicy(error)),
            };
        let now: Instant = Instant::now();
        let floor: Instant = snapshot
            .source()
            .floor()
            .unwrap_or(now)
            .max(snapshot.endpoint().floor().unwrap_or(now));
        let delay: Duration = floor.checked_duration_since(now).unwrap_or(Duration::ZERO);
        if delay > WAIT {
            return Err(Failure::Deadline);
        }
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        Ok(())
    }

    /// Supply an independent, synthetic calendar over the declared era-one dates.
    /// # Errors
    /// Refuse malformed mapping declarations rather than changing the real source.
    fn mapping(&self, uncertainty: Duration, crossing: bool) -> Result<HistoryMapping, Failure> {
        self.mapping_with_limits(
            uncertainty,
            crossing,
            self.mapping_end,
            RECEIVE_LIMIT,
            ACCEPT_LIMIT,
        )
    }

    /// Reissue the original chart with fresh source evidence.
    /// # Errors
    /// Preserve any calendar, mapping or declaration refusal.
    fn mapping_on(&self, clock: &Arc<HistoryClock>) -> Result<HistoryMapping, Failure> {
        self.mapping(Duration::ZERO, false)?
            .redeclare(|declaration: &mut HistoryDeclaration| -> () {
                declaration.clock = Arc::clone(clock);
            })
            .map_err(|_| Failure::Control)
    }

    /// Vary a single controlled lifetime while preserving the original calendar and capture bounds.
    /// # Errors
    /// Preserve an invalid profile, calendar or controlled mapping declaration.
    fn mapping_with_limits(
        &self,
        uncertainty: Duration,
        crossing: bool,
        mapping_end: Instant,
        receive_limit: Duration,
        accept_limit: Duration,
    ) -> Result<HistoryMapping, Failure> {
        controlled_mapping(
            &self.installed.expected,
            self.origin_bracket.start..mapping_end,
            uncertainty,
            crossing,
            receive_limit,
            accept_limit,
        )
    }
}

/// Construct the shared controlled original mapping for one installed source and lifetime.
/// # Errors
/// Refuse an invalid independent calendar, profile or numerical declaration.
pub(super) fn controlled_mapping(
    source: &crate::SourceConfigurationSnapshot,
    validity: Range<Instant>,
    uncertainty: Duration,
    crossing: bool,
    receive_limit: Duration,
    accept_limit: Duration,
) -> Result<HistoryMapping, Failure> {
    mapping_for_claims(
        MappingBounds::new(
            source.clone(),
            validity,
            uncertainty,
            Duration::from_nanos(1),
            accept_limit,
        ),
        history_clock()?,
        crossing,
        receive_limit,
        [PEER_RECEIVE, PEER_TRANSMIT],
    )
}

/// Create a distinct controlled chart even when all declared labels agree.
/// # Errors
/// Refuse invalid profile or generation before issuing any mapping.
pub(super) fn history_clock() -> Result<Arc<HistoryClock>, Failure> {
    history_clock_on_mapping(23)
}

/// Change only the reference chart's declaration, leaving each original
/// measurement lease and its checked generation untouched.
/// # Errors
/// Reject an invalid label, profile or domain before starting any work.
pub(super) fn history_clock_on_mapping(mapping: u64) -> Result<Arc<HistoryClock>, Failure> {
    // The ordered series fixture declares mapping 23 independently at issue.
    // Its identity chart is relative to the policy's common monotonic origin.
    let generation: NonZeroU64 = label(CLOCK_GENERATION)?;
    let zero: MonotonicNs = MonotonicNs::new(0);
    let frames: time_core::FixtureChartFrames =
        time_core::FixtureChartFrames::new(generation, label(mapping)?, label(31)?, label(37)?)
            .map_err(|_: time_core::FixtureChartError| Failure::Control)?;
    let domain: time_core::FixtureChartDomain =
        time_core::FixtureChartDomain::new(zero, zero, MonotonicNs::new(1 << 53))
            .map_err(|_: time_core::FixtureChartError| Failure::Control)?;
    Ok(Arc::new(HistoryClock::controlled(
        profile()?,
        generation,
        time_core::FixtureAffineChart::new(frames, domain, 0.0, 0.0)
            .map_err(|_: time_core::FixtureChartError| Failure::Control)?,
    )))
}

/// Bind an independently selected claim interval before joining the worker.
/// # Errors
/// Refuse invalid calendar, date and numerical declarations.
pub(super) fn mapping_for_claims(
    bounds: MappingBounds,
    clock: Arc<HistoryClock>,
    crossing: bool,
    receive_limit: Duration,
    [earliest, latest]: [u64; 2],
) -> Result<HistoryMapping, Failure> {
    let span: EraWindow = clock.profile.dates();
    let scope: LeapDateScope = LeapDateScope::new(span).map_err(|_| Failure::Control)?;
    let claim: EraWindow = EraWindow::new(ERA + i128::from(earliest), ERA + i128::from(latest))
        .map_err(|_| Failure::Control)?;
    // A controlled month boundary on 1 January 2077 lies strictly between T2 and T3.
    let baseline: [(u64, i32); 1] = [(2_272_060_800, 10)];
    let changed: [(u64, i32); 2] = [(2_272_060_800, 10), (5_585_673_600, 11)];
    let records: &[(u64, i32)] = if crossing { &changed } else { &baseline };
    let knowledge: LeapKnowledge<'_> = LeapKnowledge::new(
        records,
        LeapHistoryBefore::new(6_000_000_001).map_err(|_| Failure::Control)?,
        None,
        None,
        LeapDataIdentity::new(1, [1; 32], [2; 32]).map_err(|_| Failure::Control)?,
    )
    .map_err(|_| Failure::Control)?;
    let calendar: ReceiptCalendar =
        ReceiptCalendar::new(&knowledge, scope, claim, span, None).map_err(|_| Failure::Control)?;
    HistoryMapping::controlled(
        bounds,
        calendar,
        HistoryDeclaration {
            clock,
            quality: assumptions()?,
            precision: PRECISION,
            skew: SKEW,
            receive_limit,
            delay_ratio: None,
            path_generation: label(PATH_GENERATION)?,
        },
    )
    .map_err(|_| Failure::Control)
}

/// The shared controlled declaration covers local era-zero reads and one peer era.
/// # Errors
/// Refuse a declaration outside the admitted numeric domain.
fn profile() -> Result<ExperimentalProfile, Failure> {
    ExperimentalProfile::new(
        2_272_060_800,
        6_000_000_000,
        super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
    )
    .map_err(|_| Failure::Control)
}

/// Keep the same independently checked arithmetic assumptions in all neighboring controls.
/// # Errors
/// Preserve the checked quality constructor's refusal.
fn assumptions() -> Result<DeclaredQualityAssumptions, Failure> {
    loopback_quality_assumptions(131_072.0)
}

/// Convert an explicitly chosen nonzero fixture label.
/// # Errors
/// Refuse a zero label before constructing a declaration.
fn label(value: u64) -> Result<NonZeroU64, Failure> {
    NonZeroU64::new(value).ok_or(Failure::Control)
}

/// The test's complete one-row historical observation; equality checks exact float bits.
#[derive(PartialEq, Eq)]
struct Snapshot {
    context: DeclaredObservationContext,
    key: NonZeroU64,
    reference: (u64, bool),
    phase: i128,
    peer_distance: u64,
    precision: u64,
    admission: MonotonicNs,
    contributor: (NonZeroU64, MonotonicNs, MonotonicNs, u64),
    terms: [u64; 3],
}

impl Snapshot {
    /// Inspect the real committed Core owner, including its absence of a fitted report during warmup.
    /// # Errors
    /// Refuse missing or altered history/timing shape.
    /// # Panics
    /// Fail if the decision row, population shape or retained source context differs.
    fn inspect(source: &FixtureConditionedSource) -> Result<Self, Failure> {
        let [row]: &[ExactObservationRow] = source.history().original_rows() else {
            return Err(Failure::Control);
        };
        let [decision]: &[ExactObservationRow] = source.history().decision_rows() else {
            return Err(Failure::Control);
        };
        assert!(std::ptr::eq(row, decision));
        assert_eq!(source.history().sample_count(), 1);
        assert_eq!(source.history().retained_prefix(), 0);
        assert_eq!(source.history().configured_minimum(), 3);
        assert!(source.history().report().is_none());
        let original_context: bool = row.context() == source.history().context();
        assert!(original_context, "retained source context changed");
        let Some((admission, [contributor], terms)): Option<(
            MonotonicNs,
            &[FixtureContributor],
            FixtureProjectionTerms,
        )> = source.committed_timing() else {
            return Err(Failure::Control);
        };
        Ok(Self {
            context: row.context(),
            key: row.observation_key(),
            reference: (row.reference_whole_ns(), row.reference_half()),
            phase: row.corrected_phase_numerator(),
            peer_distance: row.peer_distance_seconds().to_bits(),
            precision: source
                .history()
                .current_precision_seconds()
                .ok_or(Failure::Control)?
                .to_bits(),
            admission,
            contributor: (
                contributor.key(),
                contributor.received_at(),
                contributor.valid_through(),
                contributor.half_delay_seconds().to_bits(),
            ),
            terms: [
                terms.half_delay_seconds().to_bits(),
                terms.dispersion_seconds().to_bits(),
                terms.skew_seconds_per_second().to_bits(),
            ],
        })
    }
}

/// Select only the original mapping and an independently chosen disruption.
struct Trial<'a> {
    mapping: Option<&'a Arc<HistoryMappingOwner>>,
    closing_mapping: Option<&'a Arc<HistoryMappingOwner>>,
    withdraw_before_receiving: bool,
    reissue_before_receiving: Option<&'a Arc<HistoryClock>>,
    closing_read: ClosingRead,
    late: Option<LateAction>,
    duplicate: bool,
    expected: ProtectedReceiptAdmission,
}

impl<'a> Trial<'a> {
    /// A trial begins with only its original mapping and expected disposition.
    fn new(
        mapping: Option<&'a Arc<HistoryMappingOwner>>,
        expected: ProtectedReceiptAdmission,
    ) -> Self {
        Self {
            mapping,
            closing_mapping: None,
            withdraw_before_receiving: false,
            reissue_before_receiving: None,
            closing_read: ClosingRead::Ordinary,
            late: None,
            duplicate: false,
            expected,
        }
    }

    /// Return the caller's cutoff and the independently expected worker expiry.
    /// Pin the start only when exercising the original full-length exchange.
    /// # Errors
    /// Refuse either unrepresentable end before reserving a worker.
    fn limits(&self, config: &mut Config) -> Result<(Instant, Instant), Failure> {
        if let ClosingRead::ExchangeEnd { start, .. } = self.closing_read {
            config.fixture_origin = Some(start);
            // Only the caller's limit goes to preparation. Independently check
            // the worker's original limit at submission and again in Core.
            Ok((
                start
                    .checked_add(Duration::from_secs(90))
                    .ok_or(Failure::Deadline)?,
                start
                    .checked_add(Duration::from_secs(60))
                    .ok_or(Failure::Deadline)?,
            ))
        } else {
            let end: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
            Ok((end, end))
        }
    }

    /// Change only the original issuer after successful join, before receiving.
    /// # Errors
    /// Refuse a missing original chart or unavailable replacement.
    /// # Panics
    /// A withdrawn original must be distinguishable from a valid successor.
    fn before_receiving(&self, fixture: &Fixture) -> Result<(), Failure> {
        if let Some(chart) = self.reissue_before_receiving {
            let supplier: &Arc<HistoryMappingOwner> = self.mapping.ok_or(Failure::Control)?;
            supplier
                .replace(Some(fixture.mapping_on(chart)?))
                .map_err(|_| Failure::Control)?;
            assert!(supplier.lease().is_some());
        } else if self.withdraw_before_receiving {
            self.mapping
                .ok_or(Failure::Control)?
                .replace(None)
                .map_err(|_| Failure::Control)?;
        }
        Ok(())
    }
}

/// Explicit observations on the original monotonic chart.
#[derive(Clone, Copy)]
enum ClosingRead {
    Ordinary,
    Cutoff,
    ExchangeEnd { start: Instant, before: Duration },
    ReceiveAge(Duration, Duration),
    AcceptanceAge(Duration, Duration),
    MappingEnd(Instant),
    SameRead,
}

/// A controlled change after numerical preparation and before final custody.
#[derive(Clone, Copy)]
enum LateAction {
    Resume,
    Stop,
    Restrict,
}

/// Exercise a separate controlled policy request and its actual restriction kernel.
/// # Errors
/// Preserve failures from the actual policy binding, request or restriction.
/// # Panics
/// Fail if the completed restriction leaves either record eligible.
pub(super) fn restrict_at_publication(
    source: &crate::SourceHandle,
    remote: SocketAddr,
) -> Result<(), SourcePolicyError> {
    use crate::source_policy::{FixtureRequest, SourceBinding, fixture_control, fixture_send};

    let binding: SourceBinding = source.bind(remote)?;
    let snapshot: SourcePolicySnapshot = source.policy_snapshot(remote)?;
    let now: Instant = Instant::now();
    let at: Instant = now
        .max(snapshot.source().floor().unwrap_or(now))
        .max(snapshot.endpoint().floor().unwrap_or(now));
    let request: Arc<()> = Arc::new(());
    let mut pending: FixtureRequest = fixture_send(&binding, &request, at)?;
    fixture_control(&binding, &mut pending, u32::from_be_bytes(*b"DENY"), at)?;
    let restricted: SourcePolicySnapshot = source.policy_snapshot(remote)?;
    assert!(restricted.source().refused() && restricted.endpoint().refused());
    Ok(())
}

/// Keep a later real worker from preceding the greatest controlled observation.
/// # Errors
/// Refuse a wait longer than the fixture's original time allowance.
pub(super) fn await_processing_floor(at: Instant) -> Result<(), Failure> {
    let delay: Duration = at.saturating_duration_since(Instant::now());
    if delay > WAIT {
        return Err(Failure::Deadline);
    }
    if !delay.is_zero() {
        std::thread::sleep(delay);
    }
    Ok(())
}

/// Original joined coordinates retained independently of the publication consumer.
struct OriginalTimes {
    opener: Arc<ManagedProtectedHistory>,
    prepare: Instant,
    original: Arc<ManagedProtectedHistory>,
    accepted: Instant,
    terminal: Instant,
    close: Instant,
    cutoff: Instant,
}

/// Original join and the independent peer observations for the same worker.
struct WorkerReadback {
    report: ManagedProtectedReport,
    times: OriginalTimes,
    peer: [super::LoopbackPeerLeg<Instant>; 2],
}

/// Retained source state, historical report and independent original times.
type TrialReadback = (Option<Snapshot>, ManagedProtectedReport, OriginalTimes);

/// Reuse one exact managed worker and its independent provider identity witness.
#[derive(Clone, Copy)]
struct ReusableTrialWorker<'a> {
    worker: &'a ManagedWorker,
    provider: &'a Arc<OnceLock<Weak<()>>>,
}

/// Execute the actual ordinary two-request worker, take the terminal receipt once,
/// and let the normal joined consumer update the original source history if eligible.
/// # Errors
/// Preserve all peer, submission, original retirement and receiving failures.
/// # Panics
/// Fail if the original admissions or measured join ages change.
fn run_trial(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    trial: &Trial<'_>,
) -> Result<TrialReadback, Failure> {
    run_trial_with_worker(fixture, slot, admission, None, trial)
}

/// Exercise one attempt using either its original single-job custody or the
/// same managed provider and slot retained by the controlled reissue sequence.
/// # Errors
/// Preserve the original worker, source and receipt failures.
/// # Panics
/// Fail if the historical receiving dispositions or original join age change.
fn run_trial_with_worker(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    reused: Option<ReusableTrialWorker<'_>>,
    trial: &Trial<'_>,
) -> Result<TrialReadback, Failure> {
    fixture.wait_for_floor()?;
    let mut owner: MutexGuard<'_, SourceHistory> = fixture
        .installed
        .authority
        .history_slot(&fixture.installed.expected)
        .map_err(Failure::SourcePolicy)?;
    let mut attempt: SourceAttempt<'_> = owner
        .begin(&fixture.installed.expected)
        .map_err(Failure::SourcePolicy)?;
    let (report, times): (ManagedProtectedReport, OriginalTimes) =
        run_worker(fixture, slot, admission, reused, trial, &mut attempt)?;
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(terminal) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        first.admission(),
        ProtectedReceiptAdmission::MappingUnavailable
    );
    assert_eq!(terminal.admission(), trial.expected);
    let expected_delay: Duration = times
        .terminal
        .checked_duration_since(times.accepted)
        .ok_or(Failure::Deadline)?;
    let original_delay: bool = terminal.acceptance_to_join_delay() == Some(expected_delay);
    assert!(original_delay, "original terminal join delay changed");
    assert!(report.receive_ages_at_terminal_join().is_some());
    drop(attempt);
    let snapshot: Option<Snapshot> = owner.committed().map(Snapshot::inspect).transpose()?;
    Ok((snapshot, report, times))
}

/// Bind the source attempt. Only late Stop, policy or power controls require the new observer.
/// # Errors
/// Preserve the original source binding, declaration and unavailable lease failures.
/// # Panics
/// Fail if the closing callback runs twice or its requested event is refused.
fn bind_trial_mapping(
    mut receiving: ManagedReceivingContext,
    fixture: &Fixture,
    trial: &Trial<'_>,
    power: &Arc<PowerTarget>,
    stop: &crate::nts_ke_experiment::StopHandle,
    visits: &Arc<AtomicUsize>,
) -> Result<ManagedReceivingContext, Failure> {
    let closing_owner: Option<Arc<HistoryMappingOwner>> = if let Some(action) = trial.late {
        let observed: Arc<AtomicUsize> = Arc::clone(visits);
        let power: Arc<PowerTarget> = Arc::clone(power);
        let stop: crate::nts_ke_experiment::StopHandle = stop.clone();
        let source: crate::SourceHandle = fixture.installed.source.clone();
        let remote: SocketAddr = fixture.remote;
        let owner: HistoryMappingOwner = HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        )
        .with_before_publish(move |_: &HistoryMappingOwner| {
            assert_eq!(observed.fetch_add(1, Ordering::AcqRel), 0);
            match action {
                LateAction::Resume => assert!(power.deliver(PowerEvent::AutomaticResume).is_ok()),
                LateAction::Stop => assert_eq!(stop.request_stop(), Ok(StopDisposition::Latched)),
                LateAction::Restrict => {
                    assert_eq!(restrict_at_publication(&source, remote), Ok(()));
                }
            }
        });
        Some(Arc::new(owner))
    } else {
        None
    };
    if let Some(mapping) = closing_owner.as_ref() {
        receiving = receiving.with_history_mapping(mapping.lease().ok_or(Failure::Control)?);
    }
    if let Some(mapping) = trial.closing_mapping {
        receiving =
            receiving.with_history_closing_mapping(mapping.lease().ok_or(Failure::Control)?);
    }
    Ok(receiving)
}

/// Challenge the consumed historical decision and, where selected, its original
/// numerical opportunity without changing the accepted processing coordinate.
/// # Errors
/// Refuse an unexpected joined operation.
/// # Panics
/// Fail if replay changes the source floor or evades the duplicate guard.
fn check_repeated_history(
    result: &mut Result<ReceivedInvocation, crate::nts_ke_experiment::RunFailed>,
    receiving: &ManagedReceivingContext,
    active: &ActivePower<'_>,
    attempt: &mut SourceAttempt<'_>,
    times: &OriginalTimes,
    duplicate: bool,
) -> Result<(), Failure> {
    let Ok(ReceivedInvocation::ManagedSuccessor(original)) = result else {
        return Err(Failure::Control);
    };
    let floor: Option<Instant> = attempt.floor();
    original.finish_source_history(receiving, active, attempt, ProtectedRequests::Successor);
    let unchanged_floor: bool = attempt.floor() == floor;
    assert!(
        unchanged_floor,
        "duplicate receipt changed the source floor"
    );
    if duplicate {
        assert_eq!(
            receiving.repeat_history_fixture(
                &[&times.opener, &times.original],
                times.close,
                active,
                attempt,
            ),
            Ok(ProtectedReceiptAdmission::HistoryDuplicate)
        );
        assert_eq!(attempt.floor(), floor);
    }
    Ok(())
}

/// Independently inspect the original peer exchange, charged work, controlled
/// event, power detachment and worker retirement.
/// # Errors
/// Preserve a missing original report or bounded retirement observation.
/// # Panics
/// Fail if any reported historical fact or retirement differs from the original.
fn finish_worker_readback(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    trial: &Trial<'_>,
    visits: &AtomicUsize,
    power: &PowerTarget,
    readback: WorkerReadback,
) -> Result<(ManagedProtectedReport, OriginalTimes), Failure> {
    let WorkerReadback {
        report,
        times,
        peer,
    }: WorkerReadback = readback;
    assert_pair_loopback_report(&report, &fixture.installed.expected, times.cutoff, peer)?;
    assert_eq!(
        report.power_observation(),
        Some(if matches!(trial.late, Some(LateAction::Resume)) {
            ManagedPowerObservation::Invalidated
        } else {
            ManagedPowerObservation::NoEventObserved
        })
    );
    assert_eq!(
        visits.load(Ordering::Acquire),
        usize::from(trial.late.is_some())
    );
    assert!(power.prepare().is_ok());
    let retirement_deadline: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    assert_eq!(
        slot.observer().poll_until(retirement_deadline),
        Observation::Taken
    );
    Ok((report, times))
}

/// Execute and retire the actual original worker while retaining the source and power owners.
/// # Errors
/// Preserve source preparation, peer, collection and original receiving failure.
/// # Panics
/// Fail if either worker or peer loses custody, a duplicate changes the source floor,
/// or the original power observation and retirement state differ.
fn run_worker(
    fixture: &Fixture,
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    reused: Option<ReusableTrialWorker<'_>>,
    trial: &Trial<'_>,
    attempt: &mut SourceAttempt<'_>,
) -> Result<(ManagedProtectedReport, OriginalTimes), Failure> {
    let mut config: Config =
        pair_loopback_config(&fixture.installed.authority, &fixture.installed.expected)?;
    let (owner_cutoff, cutoff): (Instant, Instant) = trial.limits(&mut config)?;
    let power: Arc<PowerTarget> = Arc::new(PowerTarget::new());
    let single_worker: Option<ManagedWorker> = reused.is_none().then(|| ManagedWorker::new(slot));
    let worker: &ManagedWorker = reused
        .map(|shared: ReusableTrialWorker<'_>| shared.worker)
        .or(single_worker.as_ref())
        .ok_or(Failure::Control)?;
    let original: Option<HistoryMappingLease> = match trial.mapping {
        Some(issuer) => Some(issuer.lease().ok_or(Failure::Control)?),
        None => None,
    };
    let ManagedObservedJob {
        reservation,
        active,
        stop,
        receiving,
    }: ManagedObservedJob<'_> = prepare_managed_observed(
        config,
        Some(owner_cutoff),
        worker,
        &power,
        None,
        original,
        Some(attempt),
    )
    .map_err(|_| Failure::Control)?;
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let receiving: ManagedReceivingContext =
        bind_trial_mapping(receiving, fixture, trial, &power, &stop, &visits)?;
    let provider: Arc<OnceLock<Weak<()>>> = reused.map_or_else(
        || Arc::new(OnceLock::new()),
        |shared: ReusableTrialWorker<'_>| Arc::clone(shared.provider),
    );
    let provider_retained_after_join: usize = usize::from(reused.is_some());
    let readback: WorkerReadback =
        std::thread::scope(|scope| -> Result<WorkerReadback, Failure> {
            let peer_join: PairPeerJoin<'_> =
                spawn_pair_loopback_peer(scope, &fixture.socket, LoopbackSuccessor::ApplyOrdinary)?;
            let submitted: SubmittedJob = submit_pair_loopback(
                reservation,
                admission,
                Arc::clone(&provider),
                cutoff,
                fixture.remote,
                Hooks::none(),
            )
            .map_err(|_| Failure::Control)?;
            drop(single_worker);
            let joined: ReceivingOutcome = submitted.receive().map_err(|_| Failure::Control)?;
            assert!(matches!(submitted.receive(), Err(CollectError::NotReady)));
            assert_eq!(slot.sealed_count(), Ok(0));
            assert_eq!(
                provider.get().map(Weak::strong_count),
                Some(provider_retained_after_join)
            );
            let times: OriginalTimes =
                original_times(joined.original_joined(), cutoff, trial.closing_read)?;
            let receiving: ManagedReceivingContext = times.receiving(receiving);
            trial.before_receiving(fixture)?;
            let mut result: Result<ReceivedInvocation, crate::nts_ke_experiment::RunFailed> =
                receive_managed_joined(
                    joined,
                    Some(profile()?),
                    &receiving,
                    &active,
                    Some((&mut *attempt, ProtectedRequests::Successor)),
                    #[cfg(windows)]
                    || None,
                );
            if trial.expected == ProtectedReceiptAdmission::HistoryCommitted || trial.duplicate {
                check_repeated_history(
                    &mut result,
                    &receiving,
                    &active,
                    attempt,
                    &times,
                    trial.duplicate,
                )?;
            }
            let observed: ObservedInvocation =
                finish_observing(result, &stop, Some(active), || Ok(()));
            let report: ManagedProtectedReport =
                ManagedProtectedReport::from_observed(Ok(observed))
                    .map_err(|_| Failure::Control)?;
            let peer: [super::LoopbackPeerLeg<Instant>; 2] =
                peer_join.join().map_err(|_| Failure::Control)??;
            Ok(WorkerReadback {
                report,
                times,
                peer,
            })
        })?;
    finish_worker_readback(fixture, slot, trial, &visits, &power, readback)
}

/// Observe the same two-request handoff while a path also admits triplets.
/// # Errors
/// Preserve the existing pair's refusal, original terminal and closing instant.
/// # Panics
/// Require actual retirement and the two submitted sends.
pub(super) fn observed_terminal(
    joined: &crate::nts_ke_experiment::job::JoinedOutcome,
    receiving: ManagedReceivingContext,
    cutoff: Instant,
) -> Result<
    (
        ManagedReceivingContext,
        Arc<ManagedProtectedHistory>,
        [Instant; 2],
    ),
    Failure,
> {
    assert_eq!(joined.datagram_work_snapshot(), Some((2, 2, 58)));
    assert!(joined.middle_receipt().is_none());
    let times: OriginalTimes = original_times(joined, cutoff, ClosingRead::Ordinary)?;
    Ok((
        times.receiving(receiving),
        times.original,
        [times.prepare, times.close],
    ))
}

/// Model the checked original native brackets at the actual joined allocations,
/// and select deterministic processing reads relative to the real terminal commit.
/// # Errors
/// Refuse missing or abnormal worker results and any vanished clock coordinate.
/// # Panics
/// Fail if the original worker did not retire normally or preparation misses its cutoff.
fn original_times(
    joined: &crate::nts_ke_experiment::job::JoinedOutcome,
    cutoff: Instant,
    closing_read: ClosingRead,
) -> Result<OriginalTimes, Failure> {
    assert_eq!(joined.termination, Termination::Returned);
    assert!(joined.retired);
    let first: &Arc<ManagedProtectedHistory> = joined.first_receipt().ok_or(Failure::Control)?;
    let Some(Ok(InvocationCompletion::ManagedSuccessor(terminal))) = joined.operation.as_ref()
    else {
        return Err(Failure::Control);
    };
    let Ok(ManagedSuccessorEffect::Ordinary(last)) = &terminal.result else {
        return Err(Failure::Control);
    };
    let terminal: Instant = last.history().committed_at();
    let accepted: Instant = last.history().receipt().accepted_at();
    let prepare: Instant = terminal
        .checked_add(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let close: Instant = match closing_read {
        ClosingRead::Ordinary => prepare.checked_add(Duration::from_nanos(1)),
        ClosingRead::Cutoff => Some(cutoff),
        ClosingRead::ExchangeEnd { before, .. } => cutoff.checked_sub(before),
        ClosingRead::ReceiveAge(limit, beyond) => last.history().captures()[2]
            .monotonic_after()
            .checked_add(limit)
            .and_then(|edge: Instant| edge.checked_add(beyond)),
        ClosingRead::AcceptanceAge(limit, beyond) => accepted
            .checked_add(limit)
            .and_then(|edge: Instant| edge.checked_add(beyond)),
        ClosingRead::MappingEnd(end) => Some(end),
        ClosingRead::SameRead => Some(terminal),
    }
    .ok_or(Failure::Deadline)?;
    let prepare: Instant = if matches!(closing_read, ClosingRead::SameRead) {
        terminal
    } else {
        prepare
    };
    assert!(prepare <= close);
    assert!(prepare < cutoff);
    Ok(OriginalTimes {
        opener: Arc::clone(first),
        prepare,
        original: Arc::clone(last),
        accepted,
        terminal,
        close,
        cutoff,
    })
}

impl OriginalTimes {
    /// Attach only the original pair's native brackets and controlled processing reads.
    fn receiving(&self, receiving: ManagedReceivingContext) -> ManagedReceivingContext {
        let base: u64 = 134_413_641_600_000_000;
        receiving
            .with_fixture_native_captures(
                &[Arc::clone(&self.opener), Arc::clone(&self.original)],
                [
                    FixtureNativeCapture {
                        qpc: 10,
                        filetime: [base, base + 1, base + 2],
                    },
                    FixtureNativeCapture {
                        qpc: 11,
                        filetime: [base + 2, base + 3, base + 4],
                    },
                ],
                None,
            )
            .with_observed_pair([self.terminal, self.terminal])
            .with_history_publication_reads([self.prepare, self.close])
    }
}

/// Inspect the actual committed row with separately expected signed phase, reference
/// half tick, source identity labels, inclusive lifetime and original root geometry.
/// # Errors
/// Preserve missing numerical report or unrepresentable independent chart arithmetic.
/// # Panics
/// Fail if any committed numerical, identity or timing field differs from the original.
fn assert_commit(
    fixture: &Fixture,
    row: &Snapshot,
    report: &ManagedProtectedReport,
    times: &OriginalTimes,
    ordinal: u64,
    revision: u64,
) -> Result<Instant, Failure> {
    let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal() else {
        return Err(Failure::Control);
    };
    let declared: DeclaredQualityAssumptions = assumptions()?;
    let quality: ConditionalQuality<'_, ManagedProtectedReceipt> = report
        .terminal_quality(&declared)
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    assert_joined_quality(
        &quality,
        receipt,
        &declared,
        (7, -19, 0xcafe_4321, 0xa0b0_9080),
        [PEER_RECEIVE, PEER_TRANSMIT],
    )?;
    assert_eq!(row.context.logical_source().get(), 1);
    assert_eq!(
        row.context.configuration_generation(),
        fixture.installed.expected.generation()
    );
    assert_eq!(row.context.association_generation().get(), ordinal);
    assert_eq!(row.context.clock_generation().get(), CLOCK_GENERATION);
    assert_eq!(row.context.mapping_generation().get(), revision);
    assert_eq!(row.context.path_generation().get(), PATH_GENERATION);
    assert_eq!(row.key.get(), ordinal);
    assert_eq!(row.contributor.0, row.key);
    assert_eq!(row.precision, PRECISION.to_bits());
    let origin: Instant = times
        .close
        .checked_sub(Duration::from_nanos(row.admission.nanoseconds()))
        .ok_or(Failure::Deadline)?;
    assert!(fixture.origin_bracket.start <= origin && origin <= fixture.origin_bracket.end);
    let [send, _, receive]: [SoftwareClock; 3] = receipt.application_clock_captures();
    let reference_sum: u128 = send
        .monotonic()
        .checked_duration_since(origin)
        .ok_or(Failure::Deadline)?
        .as_nanos()
        + receive
            .monotonic()
            .checked_duration_since(origin)
            .ok_or(Failure::Deadline)?
            .as_nanos();
    let exact_reference: bool =
        u128::from(row.reference.0) * 2 + u128::from(row.reference.1) == reference_sum;
    assert!(
        exact_reference,
        "committed reference differs from the original midpoint"
    );
    let wall_sum: i128 = numerics_tests::ntp_nanoseconds(send.utc())?
        + numerics_tests::ntp_nanoseconds(receive.utc())?;
    let peer_sum: i128 = ERA * 2 + i128::from(PEER_RECEIVE) + i128::from(PEER_TRANSMIT);
    let phase: i128 = 1_000_000_000 * peer_sum - (1_i128 << 32) * wall_sum;
    let exact_phase: bool = row.phase == phase && row.phase == quality.nominal_phase().numerator();
    assert!(
        exact_phase,
        "committed phase differs from the original receipt"
    );
    let exact_distance: bool = row.peer_distance == quality.peer_distance_seconds().to_bits();
    assert!(exact_distance, "committed peer distance changed");
    let half_delay: u64 = (quality.root_delay_seconds() / 2.0).to_bits();
    let exact_terms: bool = row.contributor.3 == half_delay
        && row.terms
            == [
                half_delay,
                quality.root_dispersion_seconds().to_bits(),
                SKEW.to_bits(),
            ];
    assert!(exact_terms, "committed root geometry changed");
    let expires: Instant = receipt
        .received_at()
        .checked_add(RECEIVE_LIMIT)
        .ok_or(Failure::Deadline)?
        .min(
            times
                .accepted
                .checked_add(ACCEPT_LIMIT)
                .ok_or(Failure::Deadline)?,
        )
        .min(
            times
                .cutoff
                .min(fixture.mapping_end)
                .checked_sub(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?,
        );
    let exact_lifetime: bool = origin
        .checked_add(Duration::from_nanos(row.contributor.1.nanoseconds()))
        == Some(receipt.received_at())
        && origin.checked_add(Duration::from_nanos(row.contributor.2.nanoseconds()))
            == Some(expires);
    assert!(
        exact_lifetime,
        "committed receive or eligibility cutoff changed"
    );
    Ok(origin)
}

/// Begin with a real committed row; withdraw the original issuer after the next
/// append is prepared, and then issue new evidence to the same source owner.
/// # Errors
/// Preserve fixture, worker, receiving and independent observation failures.
/// # Panics
/// Fail if withdrawal changes history, fresh reissue fails to renew it, or associations repeat.
#[test]
fn persistent_source_history_refuses_withdrawal_and_reissues() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let shared_worker: ReusableTrialWorker<'_> = ReusableTrialWorker {
        worker: &worker,
        provider: &provider,
    };
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: Arc<AtomicUsize> = Arc::clone(&visits);
    let clock: Arc<HistoryClock> = history_clock()?;
    let mapping: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(label(INITIAL_REVISION)?, fixture.mapping_on(&clock)?)
            .with_before_publish(move |owner: &HistoryMappingOwner| {
                if observed.fetch_add(1, Ordering::AcqRel) == 1 {
                    assert!(owner.replace(None).is_ok());
                }
            }),
    );
    let (first, first_report, first_times): TrialReadback = run_trial_with_worker(
        &fixture,
        &SLOT,
        &ADMISSION,
        Some(shared_worker),
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let first: Snapshot = first.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(
        &fixture,
        &first,
        &first_report,
        &first_times,
        1,
        INITIAL_REVISION,
    )?;
    assert_eq!(visits.load(Ordering::Acquire), 1);
    let (refused, refused_report, _): TrialReadback = run_trial_with_worker(
        &fixture,
        &SLOT,
        &ADMISSION,
        Some(shared_worker),
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::MappingWithdrawn),
    )?;
    assert!(refused.as_ref() == Some(&first));
    assert_eq!(visits.load(Ordering::Acquire), 2);
    assert!(mapping.lease().is_none());
    mapping
        .replace(Some(fixture.mapping_on(&clock)?))
        .map_err(|_| Failure::Control)?;
    let (fresh, fresh_report, fresh_times): TrialReadback = run_trial_with_worker(
        &fixture,
        &SLOT,
        &ADMISSION,
        Some(shared_worker),
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
    let fresh_origin: Instant = assert_commit(
        &fixture,
        &fresh,
        &fresh_report,
        &fresh_times,
        3,
        INITIAL_REVISION + 2,
    )?;
    let same_chart: bool = fresh_origin == origin;
    assert!(same_chart, "fresh reissue replaced the source chart");
    assert!(fresh.admission > first.admission);
    assert_eq!(visits.load(Ordering::Acquire), 3);
    assert!(mapping.replace(None).is_ok());
    assert_eq!(
        mapping.replace(Some(fixture.mapping(Duration::ZERO, false)?)),
        Err(ProtectedReceiptAdmission::ForeignMapping)
    );
    assert!(mapping.lease().is_none());
    let [first, refused, fresh]: [ManagedProtectedReport; 3] =
        [first_report, refused_report, fresh_report];
    let [
        ManagedProtectedTerminal::Ordinary(first),
        ManagedProtectedTerminal::Ordinary(refused),
        ManagedProtectedTerminal::Ordinary(fresh),
    ] = [first.terminal(), refused.terminal(), fresh.terminal()]
    else {
        return Err(Failure::Control);
    };
    assert!(
        !first.same_ke_association(refused)
            && !first.same_ke_association(fresh)
            && !refused.same_ke_association(fresh)
    );
    assert_eq!(provider.get().map(Weak::strong_count), Some(1));
    drop(worker);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    assert!(matches!(ADMISSION.claim(), Err(Failure::ProcessUsed)));
    Ok(())
}

/// Poison the original clock after a second append is prepared. Both the
/// closing read and later uses must fail without revising the first row.
/// # Errors
/// Preserve worker, history and mapping setup failures.
/// # Panics
/// Require the original preparation edge, the exact refusal and unchanged history.
#[cfg(panic = "unwind")]
#[test]
fn persistent_source_history_loses_clock_at_publication() -> Result<(), Failure> {
    use crate::nts_ke_experiment::receiving::history::HistoryClockClosing;
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];

    let fixture: Fixture = Fixture::new()?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let captured: Arc<HistoryClock> = Arc::clone(&clock);
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: Arc<AtomicUsize> = Arc::clone(&visits);
    let mapping: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(label(INITIAL_REVISION)?, fixture.mapping_on(&clock)?)
            .with_before_publish(move |_: &HistoryMappingOwner| -> () {
                if observed.fetch_add(1, Ordering::AcqRel) == 1 {
                    let poisoned: bool = std::panic::catch_unwind(|| -> () {
                        let Ok(_exclusive): Result<
                            HistoryClockClosing<'_>,
                            crate::ProtectedHistoryError,
                        > = captured.closing() else {
                            return;
                        };
                        std::panic::resume_unwind(Box::new(()));
                    })
                    .is_err();
                    assert!(poisoned);
                }
            }),
    );
    let (first, report, times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[0],
        &CLAIMS[0],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let original: Snapshot = first.ok_or(Failure::Control)?;
    assert_commit(&fixture, &original, &report, &times, 1, INITIAL_REVISION)?;
    for index in [1, 2] {
        let (refused, _, _): TrialReadback = run_trial(
            &fixture,
            &SLOTS[index],
            &CLAIMS[index],
            &Trial::new(Some(&mapping), ProtectedReceiptAdmission::MappingWithdrawn),
        )?;
        assert!(refused.as_ref() == Some(&original));
        assert_eq!(
            clock.closing().err(),
            Some(crate::ProtectedHistoryError::MappingWithdrawn)
        );
        assert!(!mapping.gate_is_held() && mapping.lease().is_some());
    }
    assert_eq!(visits.load(Ordering::Acquire), 2);
    Ok(())
}

/// Check equal-revision foreign custody, absent mapping, stale lease, independent
/// uncertainty, leap crossing and exact deadline against one retained owner.
/// # Errors
/// Preserve fixture, worker, receiving and independent observation failures.
/// # Panics
/// Fail if any refusal changes prior history or healthy reissue fails to renew it.
#[test]
fn persistent_source_history_refuses_foreign_and_invalid_mapping() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 8] = [const { WorkerSlot::new() }; 8];
    static ADMISSIONS: [ProcessAdmission; 8] = [const { ProcessAdmission::new() }; 8];
    let fixture: Fixture = Fixture::new()?;
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let observed: Arc<AtomicUsize> = Arc::clone(&visits);
    let original: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        )
        .with_before_publish(move |_: &HistoryMappingOwner| {
            observed.fetch_add(1, Ordering::AcqRel);
        }),
    );
    let foreign: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, false)?,
    ));
    let stale: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, false)?,
    ));
    let uncertain: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::from_nanos(2), false)?,
    ));
    let crossed: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, true)?,
    ));
    let (first, first_report, first_times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[0],
        &ADMISSIONS[0],
        &Trial::new(Some(&original), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let first: Snapshot = first.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(
        &fixture,
        &first,
        &first_report,
        &first_times,
        1,
        INITIAL_REVISION,
    )?;
    let cases: [Trial<'_>; 5] = [
        Trial {
            closing_mapping: Some(&foreign),
            // Preparation consumes this invocation even though the closing
            // issuer is foreign. Equal reads isolate the spent opportunity
            // from both chronology and the previous committed association.
            closing_read: ClosingRead::SameRead,
            duplicate: true,
            ..Trial::new(Some(&original), ProtectedReceiptAdmission::ForeignMapping)
        },
        Trial::new(None, ProtectedReceiptAdmission::MappingUnavailable),
        Trial {
            withdraw_before_receiving: true,
            ..Trial::new(Some(&stale), ProtectedReceiptAdmission::MappingWithdrawn)
        },
        Trial::new(
            Some(&uncertain),
            ProtectedReceiptAdmission::MappingUncertainty,
        ),
        Trial::new(Some(&crossed), ProtectedReceiptAdmission::HistoryCalendar),
    ];
    for ((slot, admission), case) in SLOTS[1..6].iter().zip(&ADMISSIONS[1..6]).zip(cases) {
        let (refused, _, _): TrialReadback = run_trial(&fixture, slot, admission, &case)?;
        assert!(refused.as_ref() == Some(&first));
    }
    assert_eq!(visits.load(Ordering::Acquire), 2);
    let (restored, report, times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[6],
        &ADMISSIONS[6],
        &Trial::new(Some(&original), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let restored: Snapshot = restored.ok_or(Failure::Control)?;
    let restored_origin: Instant =
        assert_commit(&fixture, &restored, &report, &times, 7, INITIAL_REVISION)?;
    let same_chart: bool = restored_origin == origin;
    assert!(same_chart, "restored mapping replaced the source chart");
    assert!(restored.admission > first.admission);
    let (expired, _, _): TrialReadback = run_trial(
        &fixture,
        &SLOTS[7],
        &ADMISSIONS[7],
        &Trial {
            closing_read: ClosingRead::Cutoff,
            ..Trial::new(Some(&original), ProtectedReceiptAdmission::Deadline)
        },
    )?;
    assert!(expired.as_ref() == Some(&restored));
    assert_eq!(visits.load(Ordering::Acquire), 4);
    Ok(())
}

/// Exercise the independent final lifetime boundaries and retain old history on refusal.
/// # Errors
/// Preserve every original worker, mapping and clock failure.
/// # Panics
/// Fail if a boundary neighbor is refused or a late refusal changes admitted state.
#[test]
fn persistent_source_history_rechecks_closing_lifetimes() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 4]; 3] = [const { [const { WorkerSlot::new() }; 4] }; 3];
    static ADMISSIONS: [[ProcessAdmission; 4]; 3] =
        [const { [const { ProcessAdmission::new() }; 4] }; 3];
    for (position, (slots, admissions)) in SLOTS.iter().zip(&ADMISSIONS).enumerate() {
        let fixture: Fixture = Fixture::new()?;
        let healthy: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        ));
        let (first, report, times): TrialReadback = run_trial(
            &fixture,
            &slots[0],
            &admissions[0],
            &Trial::new(Some(&healthy), ProtectedReceiptAdmission::HistoryCommitted),
        )?;
        let first: Snapshot = first.ok_or(Failure::Control)?;
        let origin: Instant =
            assert_commit(&fixture, &first, &report, &times, 1, INITIAL_REVISION)?;
        let limits: (Duration, Duration) = match position {
            0 => (RECEIVE_LIMIT, ACCEPT_LIMIT),
            1 => (ACCEPT_LIMIT, RECEIVE_LIMIT),
            _ => (WAIT, WAIT),
        };
        let mut previous: Snapshot = first;
        for (index, accepted) in [(1_usize, true), (2_usize, false)] {
            fixture.wait_for_floor()?;
            let end: Instant = if position == 2 {
                Instant::now()
                    .checked_add(ACCEPT_LIMIT)
                    .ok_or(Failure::Deadline)?
            } else {
                fixture.mapping_end
            };
            let owner: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
                label(INITIAL_REVISION)?,
                fixture.mapping_with_limits(Duration::ZERO, false, end, limits.0, limits.1)?,
            ));
            let beyond: Duration = if accepted {
                Duration::ZERO
            } else {
                Duration::from_nanos(1)
            };
            let closing_read: ClosingRead = match position {
                0 => ClosingRead::ReceiveAge(limits.0, beyond),
                1 => ClosingRead::AcceptanceAge(limits.1, beyond),
                _ => ClosingRead::MappingEnd(if accepted {
                    end.checked_sub(Duration::from_nanos(1))
                        .ok_or(Failure::Deadline)?
                } else {
                    end
                }),
            };
            let expected: ProtectedReceiptAdmission = if accepted {
                ProtectedReceiptAdmission::HistoryCommitted
            } else if position == 2 {
                ProtectedReceiptAdmission::MappingValidity
            } else {
                ProtectedReceiptAdmission::ReceiptAge
            };
            let (state, _, times): TrialReadback = run_trial(
                &fixture,
                &slots[index],
                &admissions[index],
                &Trial {
                    closing_read,
                    ..Trial::new(Some(&owner), expected)
                },
            )?;
            let state: Snapshot = state.ok_or(Failure::Control)?;
            if accepted {
                let original_closing: bool = origin
                    .checked_add(Duration::from_nanos(state.admission.nanoseconds()))
                    == Some(times.close);
                assert!(
                    original_closing,
                    "committed admission changed the closing coordinate"
                );
                assert!(
                    state.contributor.2 == state.admission && state.admission > previous.admission
                );
                previous = state;
            } else {
                assert!(state == previous);
            }
            await_processing_floor(times.close)?;
        }
        let (fresh, report, times): TrialReadback = run_trial(
            &fixture,
            &slots[3],
            &admissions[3],
            &Trial::new(Some(&healthy), ProtectedReceiptAdmission::HistoryCommitted),
        )?;
        let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
        let fresh_origin: Instant =
            assert_commit(&fixture, &fresh, &report, &times, 4, INITIAL_REVISION)?;
        let same_chart: bool = fresh_origin == origin;
        assert!(same_chart, "fresh reissue replaced the source chart");
        assert!(fresh.admission > previous.admission);
    }
    Ok(())
}

/// Isolate the worker's exclusive end from a later caller and longer receipt lifetimes.
/// # Errors
/// Preserve loopback, source and controlled time failures.
/// # Panics
/// Fail if Core loses the last eligible tick or replaces history at equality.
#[test]
fn persistent_source_history_keeps_the_original_exchange_end() -> Result<(), Failure> {
    static SLOTS: [[WorkerSlot; 2]; 2] = [const { [const { WorkerSlot::new() }; 2] }; 2];
    static ADMISSIONS: [[ProcessAdmission; 2]; 2] =
        [const { [const { ProcessAdmission::new() }; 2] }; 2];
    for ((slots, admissions), before) in SLOTS
        .iter()
        .zip(&ADMISSIONS)
        .zip([Duration::from_nanos(1), Duration::ZERO])
    {
        let fixture: Fixture = Fixture::new()?;
        let first: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping(Duration::ZERO, false)?,
        ));
        let (prior, report, times): TrialReadback = run_trial(
            &fixture,
            &slots[0],
            &admissions[0],
            &Trial::new(Some(&first), ProtectedReceiptAdmission::HistoryCommitted),
        )?;
        let prior: Snapshot = prior.ok_or(Failure::Control)?;
        let origin: Instant =
            assert_commit(&fixture, &prior, &report, &times, 1, INITIAL_REVISION)?;
        fixture.wait_for_floor()?;
        let start: Instant = Instant::now();
        let lifetime: Duration = Duration::from_secs(120);
        let end: Instant = start.checked_add(lifetime).ok_or(Failure::Deadline)?;
        let owner: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.mapping_with_limits(Duration::ZERO, false, end, lifetime, lifetime)?,
        ));
        let expected: ProtectedReceiptAdmission = if before.is_zero() {
            ProtectedReceiptAdmission::Deadline
        } else {
            ProtectedReceiptAdmission::HistoryCommitted
        };
        let (row, _, times): TrialReadback = run_trial(
            &fixture,
            &slots[1],
            &admissions[1],
            &Trial {
                closing_read: ClosingRead::ExchangeEnd { start, before },
                ..Trial::new(Some(&owner), expected)
            },
        )?;
        let row: Snapshot = row.ok_or(Failure::Control)?;
        let history: MutexGuard<'_, SourceHistory> = fixture
            .installed
            .authority
            .history_slot(&fixture.installed.expected)
            .map_err(Failure::SourcePolicy)?;
        assert!(history.latest_attempt(&fixture.installed.expected, label(2)?));
        assert_eq!(history.floor(), Some(times.close));
        if before.is_zero() {
            assert!(row == prior);
        } else {
            assert_eq!(row.key.get(), 2);
            assert!(row.admission > prior.admission && row.contributor.2 == row.admission);
            assert_eq!(
                origin.checked_add(Duration::from_nanos(row.admission.nanoseconds())),
                Some(times.close)
            );
        }
    }
    Ok(())
}

/// Invalidate the live guards after preparation and replay at an equal processing instant.
/// # Errors
/// Preserve the original worker or policy failure.
/// # Panics
/// Fail if a late guard or the spent opportunity permits replacement.
#[test]
fn persistent_source_history_rechecks_closing_authority() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
    static ADMISSIONS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
    let mut fixture: Fixture = Fixture::new()?;
    let mapping: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping(Duration::ZERO, false)?,
    ));
    let (first, report, times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[0],
        &ADMISSIONS[0],
        &Trial {
            closing_read: ClosingRead::SameRead,
            duplicate: true,
            ..Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted)
        },
    )?;
    let first: Snapshot = first.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(&fixture, &first, &report, &times, 1, INITIAL_REVISION)?;
    let disruptions: [(LateAction, ProtectedReceiptAdmission); 3] = [
        (
            LateAction::Resume,
            ProtectedReceiptAdmission::PowerInvalidated,
        ),
        (
            LateAction::Stop,
            ProtectedReceiptAdmission::ControlUnavailable,
        ),
        (
            LateAction::Restrict,
            ProtectedReceiptAdmission::SourcePolicy(SourcePolicyError::Disabled),
        ),
    ];
    for (index, (action, expected)) in disruptions.into_iter().enumerate() {
        let (state, _, _): TrialReadback = run_trial(
            &fixture,
            &SLOTS[index + 1],
            &ADMISSIONS[index + 1],
            &Trial {
                late: Some(action),
                ..Trial::new(None, expected)
            },
        )?;
        assert!(state.as_ref() == Some(&first));
    }
    let source: crate::SourcePolicyTarget = fixture
        .installed
        .authority
        .source_target(&fixture.installed.source)
        .map_err(Failure::SourcePolicy)?;
    let endpoint: crate::SourcePolicyTarget = fixture
        .installed
        .authority
        .endpoint_target(fixture.remote)
        .map_err(Failure::SourcePolicy)?;
    fixture
        .installed
        .authority
        .reenable(&[source, endpoint])
        .map_err(Failure::SourcePolicy)?;
    let (fresh, report, times): TrialReadback = run_trial(
        &fixture,
        &SLOTS[4],
        &ADMISSIONS[4],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
    let fresh_origin: Instant =
        assert_commit(&fixture, &fresh, &report, &times, 5, INITIAL_REVISION)?;
    let same_chart: bool = fresh_origin == origin;
    assert!(same_chart, "fresh reissue replaced the source chart");
    assert!(fresh.admission > first.admission);
    Ok(())
}

/// Cross a series request with a genuinely retired, measured two-reply job.
/// The public report must refuse the selection before any numerical replacement.
/// # Errors
/// Preserve local timing, publication owner, actual peer and retirement failures.
/// # Panics
/// Require the original work, cleanup, processing floor and previously committed row.
fn refuse_crossed_successor(
    fixture: &Fixture,
    issuer: &Arc<HistoryMappingOwner>,
    saved: &Snapshot,
) -> Result<(), Failure> {
    use std::cell::Cell;
    use std::num::NonZeroU32;

    use crate::nts_ke_experiment::job::{SubmissionReservation, SubmitError};
    use crate::{ManagedProtectedSeriesReport, SourceProtectedProbeFailure};

    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    fixture.wait_for_floor()?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let closed: Cell<bool> = Cell::new(false);
    let mut terminal: Option<Instant> = None;
    let installed: &LoopbackSource = &fixture.installed;
    let rejected: SourceProtectedProbeFailure =
        std::thread::scope(|scope| -> Result<SourceProtectedProbeFailure, Failure> {
            let peer: PairPeerJoin<'_> =
                spawn_pair_loopback_peer(scope, &fixture.socket, LoopbackSuccessor::ApplyOrdinary)?;
            let outcome: Result<ManagedProtectedSeriesReport, SourceProtectedProbeFailure> =
                installed.authority.invoke_series_for_test(
                    (
                        &installed.expected,
                        Some(issuer.lease().ok_or(Failure::Control)?),
                    ),
                    cutoff,
                    &SLOT,
                    |_: Arc<PowerTarget>| {
                        Ok(|| {
                            assert!(!closed.replace(true));
                            Err(NonZeroU32::MIN)
                        })
                    },
                    |reservation: SubmissionReservation,
                     selected: ProtectedRequests|
                     -> Result<SubmittedJob, SubmitError> {
                        assert!(matches!(selected, ProtectedRequests::History));
                        submit_pair_loopback(
                            reservation,
                            &ADMISSION,
                            Arc::clone(&provider),
                            cutoff,
                            fixture.remote,
                            Hooks::none(),
                        )
                    },
                    |receiving: ManagedReceivingContext, joined: &ReceivingOutcome| {
                        let original: &crate::nts_ke_experiment::job::JoinedOutcome =
                            joined.original_joined();
                        let Ok(times) = original_times(original, cutoff, ClosingRead::Ordinary)
                        else {
                            return receiving;
                        };
                        // Real readiness can consume extra attempts on either leg.
                        assert!(matches!(
                            original.datagram_work_snapshot(),
                            Some((2, 2, 0..=58))
                        ));
                        let Some(Ok(InvocationCompletion::ManagedSuccessor(last))) =
                            original.operation.as_ref()
                        else {
                            return receiving;
                        };
                        assert_eq!(
                            last.remaining_association_work,
                            Some((30, 30, 131_072 - 156 - 140))
                        );
                        assert!(original.middle_receipt().is_none());
                        terminal = Some(times.terminal);
                        times.receiving(receiving)
                    },
                );
            let _: [super::LoopbackPeerLeg<Instant>; 2] =
                peer.join().map_err(|_| Failure::Control)??;
            outcome.err().ok_or(Failure::Control)
        })?;
    assert_eq!(rejected.labels(), ("currentness", "control"));
    assert!(rejected.retained_first().is_none() && rejected.retained_middle().is_none());
    assert_eq!(rejected.power_unregistration_error(), Some(NonZeroU32::MIN));
    assert!(closed.get() && !rejected.power_stop_failed());
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    assert_eq!(SLOT.observer().poll_until(cutoff), Observation::Taken);
    let owner: MutexGuard<'_, SourceHistory> = installed
        .authority
        .history_slot(&installed.expected)
        .map_err(Failure::SourcePolicy)?;
    assert!(owner.latest_attempt(&installed.expected, label(2)?));
    let retained: Snapshot = Snapshot::inspect(owner.committed().ok_or(Failure::Control)?)?;
    assert!(
        &retained == saved,
        "a refused request plan replaced the committed Core row"
    );
    assert_eq!(owner.floor(), Some(terminal.ok_or(Failure::Control)?));
    Ok(())
}

/// Use a single source and worker across an absent lease and a complete
/// replacement while the original joined receipt awaits its owner.
/// # Errors
/// Preserve acquisition, mapping, worker retirement and Core history failures.
/// # Panics
/// A later valid revision must never rescue this job or renew its freshness.
#[test]
fn persistent_source_history_uses_only_the_prepared_revision() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let shared: ReusableTrialWorker<'_> = ReusableTrialWorker {
        worker: &worker,
        provider: &provider,
    };
    let clock: Arc<HistoryClock> = history_clock()?;
    let issuer: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.mapping_on(&clock)?,
    ));
    let acquire = |trial: &Trial<'_>| -> Result<TrialReadback, Failure> {
        run_trial_with_worker(&fixture, &SLOT, &ADMISSION, Some(shared), trial)
    };
    let healthy: Trial<'_> = Trial::new(Some(&issuer), ProtectedReceiptAdmission::HistoryCommitted);
    let (saved, report, times): TrialReadback = acquire(&healthy)?;
    let saved: Snapshot = saved.ok_or(Failure::Control)?;
    let origin: Instant = assert_commit(&fixture, &saved, &report, &times, 1, INITIAL_REVISION)?;
    let ManagedProtectedTerminal::Ordinary(first) = report.terminal() else {
        return Err(Failure::Control);
    };
    refuse_crossed_successor(&fixture, &issuer, &saved)?;
    let missing: Trial<'_> = Trial::new(None, ProtectedReceiptAdmission::MappingUnavailable);
    let replaced: Trial<'_> = Trial {
        reissue_before_receiving: Some(&clock),
        ..Trial::new(Some(&issuer), ProtectedReceiptAdmission::MappingWithdrawn)
    };
    for refusal in [missing, replaced] {
        let (unchanged, declined, _): TrialReadback = acquire(&refusal)?;
        assert!(unchanged.as_ref() == Some(&saved));
        let ManagedProtectedTerminal::Ordinary(last) = declined.terminal() else {
            return Err(Failure::Control);
        };
        assert!(!first.same_ke_association(last));
    }
    let (fresh, renewed, final_times): TrialReadback = acquire(&healthy)?;
    let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
    let next: Instant = assert_commit(
        &fixture,
        &fresh,
        &renewed,
        &final_times,
        5,
        INITIAL_REVISION + 1,
    )?;
    let same_origin: bool = next == origin;
    assert!(same_origin, "reissue moved the source origin");
    assert!(fresh.admission > saved.admission);
    assert!(fresh.context.association_generation() > saved.context.association_generation());
    drop(worker);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    Ok(())
}
