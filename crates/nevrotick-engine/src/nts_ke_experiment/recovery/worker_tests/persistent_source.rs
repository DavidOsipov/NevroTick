// SPDX-License-Identifier: GPL-2.0-only
//! Actual successive joined workers directed at one persistent source history.

use std::ffi::OsString;
use std::net::{SocketAddr, UdpSocket};
use std::num::NonZeroU64;
use std::ops::Range;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use time_core::ConfiguredQuorum;
use time_core::leap::LeapContext;
use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedSource, FixtureContributor,
    FixtureProjectionTerms,
};
use time_domain::MonotonicDurationNs;
use time_domain::{
    EraWindow, LeapAtDayEnd, LeapDataIdentity, LeapDateScope, LeapEventKnowledge,
    LeapHistoryBefore, LeapKnowledge, MonotonicNs,
};

use super::{
    LoopbackSource, LoopbackSuccessor, PairPeerJoin, WAIT, assert_joined_quality,
    assert_pair_loopback_report, bind_managed_loopback_peer, loopback_quality_assumptions,
    numerics_tests, pair_loopback_config, prepare_loopback_source, spawn_pair_loopback_peer,
    submit_pair_loopback,
};
use crate::cadence::{
    CadenceChange, CadenceClaimIdentity, CadenceDeferral, CadenceEvidence, CadenceHold,
    CadenceObservation, CadencePolicyIssuer, CadenceRefusal, CadenceRequest, CadenceRoundOutcome,
    CadenceRoundReceipt, CadenceStatus, CadenceSuccessor, CadenceTiming, CadenceTrigger,
    CadenceUpdate, ControlledCadence, ControlledCadenceClock,
};
use crate::nts_ke_experiment::datagram::tests::{LoopbackPeerLeg, serve_initial, serve_series};
use crate::nts_ke_experiment::datagram::{ManagedProtectedHistory, ReceivedInvocation};
use crate::nts_ke_experiment::job::{
    CollectError, Hooks, ManagedWorker, Observation, ProtectedRequests, ReceivingOutcome,
    SubmittedJob, Termination, WorkerSlot,
};
use crate::nts_ke_experiment::managed_preview::{
    CatalogueComparison, CataloguePasses, selected_probe, selected_series_probe,
};
use crate::nts_ke_experiment::power_target::{
    ActivePower, ManagedPowerObservation, PowerEvent, PowerTarget,
};
use crate::nts_ke_experiment::profile::{FullAuthenticationBracket, StrictProfile};
use crate::nts_ke_experiment::receiving::{
    FixtureNativeCapture, HistoryClock, HistoryDeclaration, HistoryMapping, HistoryMappingLease,
    HistoryMappingOwner, ManagedReceivingContext, MappingBounds, SourceAttempt, SourceHistory,
};
use crate::nts_ke_experiment::{
    Config, Failure, InvocationCompletion, KeOrigin, ManagedObservedJob, ManagedSuccessorEffect,
    ObservedInvocation, ProcessAdmission, StopDisposition, finish_observing, output,
    prepare_managed_observed, receive_managed_joined,
};
use crate::source_policy::AcquisitionTarget;
use crate::{
    ConditionalQuality, DeclaredQualityAssumptions, ExperimentalProfile, ManagedProtectedPlan,
    ManagedProtectedReceipt, ManagedProtectedReport, ManagedProtectedTerminal,
    ProtectedLeapAssessment, ProtectedLeapWarning, ProtectedReceiptAdmission, SoftwareClock,
    SourcePolicyError, SourcePolicySnapshot, SourceProtectedProbeFailure, SourceScale,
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
        clock_on_calendar(23, ledger(crossing, 6_000_000_001, 1)?)?,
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
    clock_on_calendar(mapping, ledger(false, 6_000_000_001, 1)?)
}

/// Issue a second revision with coverage ending at the last whole second.
/// # Errors
/// Preserve domain and clock construction failures.
pub(super) fn uncovered_clock() -> Result<Arc<HistoryClock>, Failure> {
    clock_on_calendar(23, ledger(false, 6_000_000_000, 2)?)
}

/// Supply one immutable release fixture before any member is issued.
/// # Errors
/// Refuse an invalid label, profile or domain before starting any work.
fn clock_on_calendar(
    mapping: u64,
    calendar: LeapKnowledge<'static>,
) -> Result<Arc<HistoryClock>, Failure> {
    // This model reserves 120 seconds on each side for the 60-second job,
    // 30-second residual and 30 seconds of additional timing uncertainty.
    // It selects no bounds for a Windows clock or an actuation.
    clock_for_interval(mapping, calendar, profile()?, 2_272_060_800_i128 << 32)
}

/// Supply the complete independent exchange support before issuing a lease.
/// # Errors
/// Preserve invalid chart, date and calendar declarations.
fn clock_for_interval(
    mapping: u64,
    calendar: LeapKnowledge<'static>,
    exchange: ExperimentalProfile,
    protection_start: i128,
) -> Result<Arc<HistoryClock>, Failure> {
    let frames: time_core::FixtureChartFrames = time_core::FixtureChartFrames::new(
        label(CLOCK_GENERATION)?,
        label(mapping)?,
        label(31)?,
        label(37)?,
    )
    .map_err(|_: time_core::FixtureChartError| Failure::Control)?;
    clock_in_frames(frames, calendar, exchange, protection_start)
}

/// Bind the declared event-free segment to the selected clock frames.
/// # Errors
/// Reject an unsupported date, profile or chart before offering it.
fn clock_in_frames(
    frames: time_core::FixtureChartFrames,
    calendar: LeapKnowledge<'static>,
    exchange: ExperimentalProfile,
    protection_start: i128,
) -> Result<Arc<HistoryClock>, Failure> {
    let span: EraWindow = EraWindow::new(protection_start, (6_000_000_121_i128 << 32) - 1)
        .map_err(|_| Failure::Control)?;
    let protection: LeapDateScope = LeapDateScope::new(span).map_err(|_| Failure::Control)?;
    let context: LeapContext<'static> =
        LeapContext::new(calendar, exchange.dates(), protection).map_err(|_| Failure::Control)?;
    let generation: NonZeroU64 = frames.source_frame();
    let zero: MonotonicNs = MonotonicNs::new(0);
    let domain: time_core::FixtureChartDomain =
        time_core::FixtureChartDomain::new(zero, zero, MonotonicNs::new(1 << 53))
            .map_err(|_: time_core::FixtureChartError| Failure::Control)?;
    Ok(Arc::new(
        HistoryClock::controlled(
            exchange,
            &context,
            generation,
            time_core::FixtureAffineChart::new(frames, domain, 0.0, 0.0)
                .map_err(|_: time_core::FixtureChartError| Failure::Control)?,
        )
        .map_err(|_| Failure::Control)?,
    ))
}

/// Bind an independently selected claim interval before joining the worker.
/// # Errors
/// Refuse invalid calendar, date and numerical declarations.
pub(super) fn mapping_for_claims(
    bounds: MappingBounds,
    clock: Arc<HistoryClock>,
    receive_limit: Duration,
    claims: [u64; 2],
) -> Result<HistoryMapping, Failure> {
    let calendar: LeapContext<'static> = *clock.calendar();
    mapping_with_calendar(bounds, clock, receive_limit, claims, &calendar)
}

/// Keep these fixtures independent of host time. Public labels may coincide.
/// # Errors
/// Reject invalid coverage, revision or signed records.
fn ledger(
    crossing: bool,
    history_before: u64,
    revision: u64,
) -> Result<LeapKnowledge<'static>, Failure> {
    // A controlled month boundary on 1 January 2077 lies strictly between T2 and T3.
    const BASELINE: [(u64, i32); 1] = [(2_272_060_800, 10)];
    const CHANGED: [(u64, i32); 2] = [(2_272_060_800, 10), (5_585_673_600, 11)];
    LeapKnowledge::new(
        if crossing { &CHANGED } else { &BASELINE },
        LeapHistoryBefore::new(history_before).map_err(|_| Failure::Control)?,
        None,
        None,
        LeapDataIdentity::new(revision, [1; 32], [2; 32]).map_err(|_| Failure::Control)?,
    )
    .map_err(|_| Failure::Control)
}

/// Supply the clock's own inputs, except in the substitution control.
/// # Errors
/// Refuse unsupported coverage, claims or clock and quality declarations.
fn mapping_with_calendar(
    bounds: MappingBounds,
    clock: Arc<HistoryClock>,
    receive_limit: Duration,
    [earliest, latest]: [u64; 2],
    calendar: &LeapContext<'static>,
) -> Result<HistoryMapping, Failure> {
    let claim: EraWindow = EraWindow::new(ERA + i128::from(earliest), ERA + i128::from(latest))
        .map_err(|_| Failure::Control)?;
    HistoryMapping::controlled(
        bounds,
        calendar,
        claim,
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
        2_272_060_920,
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
    /// Stage a numerically valid chart with clock and mapping roles crossed.
    TransposeFrames,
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
    seed_restriction(source, remote, *b"DENY")
}

/// Feed the selected refusal through the actual debit and control owner.
/// # Errors
/// Preserve correlation, binding or policy refusal.
/// # Panics
/// Require both direct records to retain the restriction.
fn seed_restriction(
    source: &crate::SourceHandle,
    remote: SocketAddr,
    code: [u8; 4],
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
    fixture_control(&binding, &mut pending, u32::from_be_bytes(code), at)?;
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
    peer: [LoopbackPeerLeg<Instant>; 2],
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
    attempt.transpose_frames = matches!(trial.late, Some(LateAction::TransposeFrames));
    let (report, times): (ManagedProtectedReport, OriginalTimes) =
        run_worker(fixture, slot, admission, reused, trial, &mut attempt)?;
    assert_eq!(
        attempt.publications,
        usize::from(trial.expected == ProtectedReceiptAdmission::HistoryCommitted)
    );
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
                LateAction::TransposeFrames => {}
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
    let retained: usize = usize::from(reused.is_some());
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
            let joined: ReceivingOutcome = submitted.receive().map_err(|_| Failure::Control)?;
            assert!(matches!(submitted.receive(), Err(CollectError::NotReady)));
            assert_eq!(slot.sealed_count(), Ok(0));
            assert_eq!(provider.get().map(Weak::strong_count), Some(1));
            let times: OriginalTimes =
                original_times(joined.original_joined(), cutoff, trial.closing_read)?;
            let mut receiving: ManagedReceivingContext = times.receiving(receiving);
            receiving.provider_witness = provider.get().cloned();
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
            drop(single_worker);
            assert_eq!(provider.get().map(Weak::strong_count), Some(retained));
            let observed: ObservedInvocation =
                finish_observing(result, &stop, Some(active), || Ok(()));
            let report: ManagedProtectedReport = ManagedProtectedReport::from_plan(
                Ok(observed),
                ManagedProtectedPlan::OneAuthenticatedSuccessor,
                Some(attempt),
            )
            .map_err(|_| Failure::Control)?;
            let peer: [LoopbackPeerLeg<Instant>; 2] =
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
        let start: u32 = super::next_capture_window();
        let base: u64 = 134_413_641_600_000_000 + u64::from(start);
        receiving
            .with_fixture_native_captures(
                &[Arc::clone(&self.opener), Arc::clone(&self.original)],
                [
                    FixtureNativeCapture {
                        qpc: 10 + i64::from(start),
                        filetime: [base, base + 1, base + 2],
                    },
                    FixtureNativeCapture {
                        qpc: 11 + i64::from(start),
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
    assert_publication(row, report)?;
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

/// Compare the public historical receipt with the locked Core contribution.
/// # Errors
/// Refuse a missing admission or an unrepresentable input.
/// # Panics
/// Fail on any change of original identity, time or cutoff.
fn assert_publication(row: &Snapshot, report: &ManagedProtectedReport) -> Result<(), Failure> {
    let evidence: &crate::ProtectedSeriesEvidence<1> = report.evidence().ok_or(Failure::Control)?;
    let [input] = evidence.inputs();
    assert!(evidence.context() == row.context && evidence.admitted_at() == row.admission);
    assert_eq!(input.observation_key(), row.key);
    assert_eq!(input.observation_key(), row.contributor.0);
    assert_eq!(input.received_at(), row.contributor.1);
    assert_eq!(input.valid_through(), row.contributor.2);
    Ok(())
}

/// Original era-one T2 and T3 of the existing sealed first reply.
const SINGLE_STAMPS: [u64; 2] = [0x2233_4455_6677_8899, 0x3344_5566_7788_99aa];

impl Fixture {
    /// Bound the controlled calendar to the original installed source and job lifetime.
    fn single_bounds(&self) -> MappingBounds {
        MappingBounds::new(
            self.installed.expected.clone(),
            self.origin_bracket.start..self.mapping_end,
            Duration::ZERO,
            Duration::from_nanos(1),
            ACCEPT_LIMIT,
        )
    }

    /// Retain the original source and chart for fresh issuance.
    /// # Errors
    /// Preserve invalid calendar, bounds and quality declarations.
    fn single_mapping(&self, clock: &Arc<HistoryClock>) -> Result<HistoryMapping, Failure> {
        mapping_for_claims(
            self.single_bounds(),
            Arc::clone(clock),
            RECEIVE_LIMIT,
            SINGLE_STAMPS,
        )
    }

    /// Read exactly one committed original from the installed slot.
    /// # Errors
    /// Refuse a changed owner, missing epoch or additional row.
    fn single_row(&self) -> Result<Snapshot, Failure> {
        let owner: MutexGuard<'_, SourceHistory> = self
            .installed
            .authority
            .history_slot(&self.installed.expected)
            .map_err(Failure::SourcePolicy)?;
        Snapshot::inspect(owner.committed().ok_or(Failure::Control)?)
    }
}

/// Check the single job before the real join consumer. Vary only the
/// guarded closing instant and the controlled local clock observations.
/// # Panics
/// Fail if another packet was sent, a nonterminal exists or the worker did not retire.
fn single_capture(
    context: ManagedReceivingContext,
    joined: &ReceivingOutcome,
    close: Option<Duration>,
) -> ManagedReceivingContext {
    let original = joined.original_joined();
    assert_eq!(original.termination, Termination::Returned);
    assert!(
        original.retired
            && original.first_receipt().is_none()
            && original.middle_receipt().is_none()
    );
    assert!(matches!(
        original.datagram_work_snapshot(),
        Some((1, 1, 0..=61))
    ));
    let Some(Ok(InvocationCompletion::ManagedSuccessor(result))) = original.operation.as_ref()
    else {
        return context;
    };
    let Ok(ManagedSuccessorEffect::Ordinary(last)) = &result.result else {
        return context;
    };
    let committed: Instant = last.history().committed_at();
    let end: Instant = match close {
        None => committed,
        Some(age) => {
            let Some(end) = last.history().received_at().checked_add(age) else {
                return context;
            };
            end
        }
    };
    let start: u32 = super::next_capture_window();
    let wall: u64 = 134_413_641_600_000_000 + u64::from(start);
    context
        .with_fixture_native_captures(
            &[Arc::clone(last)],
            [FixtureNativeCapture {
                qpc: 10 + i64::from(start),
                filetime: [wall, wall + 1, wall + 2],
            }],
            None,
        )
        .with_observed_at(committed)
        .with_history_publication_reads([committed, end])
}

/// Borrow the serial owner for one ordinary request. Its provider must outlive the job.
/// # Errors
/// Preserve setup, worker, peer and admission failures.
/// # Panics
/// Require exact packet accounting, plan selection and the expected disposition.
fn single_job(
    fixture: &Fixture,
    worker: ReusableTrialWorker<'_>,
    admission: &'static ProcessAdmission,
    issuer: Option<&Arc<HistoryMappingOwner>>,
    close: Option<Duration>,
    expected: Option<ProtectedReceiptAdmission>,
    reply: &'static [u8],
) -> Result<Option<ManagedProtectedReport>, Failure> {
    exchange(
        fixture,
        (worker.worker, worker.provider, 1),
        admission,
        issuer,
        (close, |_: &mut Arc<KeOrigin>| {}),
        expected,
        reply,
    )
}

/// Exercise the same facade with its own handle or the serial caller's loan.
/// The controlled hook observes or challenges the original only after
/// retirement. It cannot influence the handshake, submission or debit.
/// # Errors
/// Preserve setup, peer, join and ordinary admission failures.
/// # Panics
/// Require the original plan and provider lifetime through the decision and close.
fn exchange(
    fixture: &Fixture,
    (worker, provider, retained): (
        impl std::borrow::Borrow<ManagedWorker>,
        &Arc<OnceLock<Weak<()>>>,
        usize,
    ),
    admission: &'static ProcessAdmission,
    issuer: Option<&Arc<HistoryMappingOwner>>,
    (close, observe): (Option<Duration>, impl FnOnce(&mut Arc<KeOrigin>)),
    expected: Option<ProtectedReceiptAdmission>,
    reply: &'static [u8],
) -> Result<Option<ManagedProtectedReport>, Failure> {
    fixture.wait_for_floor()?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let mapping: Option<HistoryMappingLease> = issuer
        .map(|owner| owner.lease().ok_or(Failure::Control))
        .transpose()?;
    let plan: ManagedProtectedPlan = if expected.is_some() {
        ManagedProtectedPlan::OneAuthenticatedExchange
    } else {
        ManagedProtectedPlan::OneAuthenticatedSuccessor
    };
    let (outcome, seen): ProbeExchange =
        std::thread::scope(|scope| -> Result<ProbeExchange, Failure> {
            let peer: std::thread::ScopedJoinHandle<'_, Result<LoopbackPeerLeg<Instant>, Failure>> =
                std::thread::Builder::new()
                    .spawn_scoped(scope, || {
                        serve_initial(&fixture.socket, reply, || Ok(Instant::now()))
                    })
                    .map_err(|_| Failure::Control)?;
            let outcome: ProbeOutcome = fixture.installed.authority.invoke_plan_with(
                (&fixture.installed.expected, mapping, Some(cutoff), plan),
                worker,
                |_| {
                    Ok(|| {
                        assert_eq!(provider.get().map(Weak::strong_count), Some(retained));
                        Ok(())
                    })
                },
                |reservation, requests| {
                    let selected: ProtectedRequests = if expected.is_some() {
                        assert!(requests == ProtectedRequests::Single);
                        requests
                    } else {
                        assert!(requests == ProtectedRequests::Successor);
                        ProtectedRequests::Single
                    };
                    super::submit_selected_loopback(
                        (reservation, selected),
                        admission,
                        Arc::clone(provider),
                        cutoff,
                        (fixture.remote, None),
                        Hooks::none(),
                    )
                },
                |context, joined| {
                    let mut captured: ManagedReceivingContext =
                        single_capture(context, joined, close);
                    captured.provider_witness = provider.get().cloned();
                    assert!(captured.provider_witness.is_some());
                    observe(captured.fixture_origin_ke());
                    captured
                },
                #[cfg(windows)]
                None,
            );
            Ok((outcome, peer.join().map_err(|_| Failure::Control)??))
        })?;
    assert_eq!(provider.get().map(Weak::strong_count), Some(retained));
    let Some(disposition) = expected else {
        let Err(error) = outcome else {
            return Err(Failure::Control);
        };
        assert_eq!(error.labels(), ("currentness", "control"));
        return Ok(None);
    };
    let report: ManagedProtectedReport = outcome.map_err(|_| Failure::Control)?;
    assert_single_job(
        &report,
        seen,
        disposition,
        ManagedPowerObservation::NoEventObserved,
        reply.len(),
    )?;
    assert_eq!(report.power_unregistration_error(), None);
    Ok(Some(report))
}

/// Match a terminal report to the one request observed by the peer.
/// # Errors
/// Refuse a non-ordinary result for the sealed ordinary fixture.
/// # Panics
/// Require the selected plan, work, endpoint, chronology and publication.
fn assert_single_job(
    report: &ManagedProtectedReport,
    seen: LoopbackPeerLeg<Instant>,
    admission: ProtectedReceiptAdmission,
    power: ManagedPowerObservation,
    reply_bytes: usize,
) -> Result<(), Failure> {
    let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        report.plan(),
        ManagedProtectedPlan::OneAuthenticatedExchange
    );
    assert!(report.first().is_none() && report.native_capture_pair().is_none());
    assert!(report.receive_ages_at_terminal_join().is_none() && report.first_nak_at().is_none());
    assert_eq!(report.power_observation(), Some(power));
    assert_eq!(
        (report.attempted_sends(), report.fully_submitted_sends()),
        (1, 1)
    );
    assert_eq!(
        report.remaining_association_work(),
        Some((31, 31, 131_072 - reply_bytes))
    );
    assert!(report.remaining_driver_work() <= 61);
    assert_eq!(receipt.local_endpoint(), seen.client_endpoint);
    assert_eq!(receipt.peer_endpoint(), seen.peer_endpoint);
    assert!(seen.received <= seen.sending && seen.sending <= receipt.received_at());
    assert_eq!(receipt.admission(), admission);
    assert_eq!(
        receipt.leap_assessment().is_some(),
        admission == ProtectedReceiptAdmission::HistoryCommitted
    );
    assert_eq!(
        report.evidence().is_some(),
        admission == ProtectedReceiptAdmission::HistoryCommitted
    );
    Ok(())
}

/// Transfer the worker by value as the native one-job caller does. An
/// independent second process fixture loses its mapping just before closing.
/// # Errors
/// Preserve source, controlled issuance, acquisition and snapshot failures.
/// # Panics
/// The provider must span both real writes and the late refusal, then retire.
#[test]
fn owned_exchange_retains_provider_until_history_decision() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let fixture: Fixture = Fixture::new()?;
    let clock: Arc<HistoryClock> = history_clock()?;
    let run = |index: usize, withdraw: bool| -> Result<ManagedProtectedReport, Failure> {
        let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
        let witness: Arc<OnceLock<Weak<()>>> = Arc::clone(&provider);
        let original: Arc<OnceLock<Weak<KeOrigin>>> = Arc::new(OnceLock::new());
        let live: Arc<OnceLock<Weak<KeOrigin>>> = Arc::clone(&original);
        let issuer: Arc<HistoryMappingOwner> = Arc::new(
            HistoryMappingOwner::new(label(INITIAL_REVISION)?, fixture.single_mapping(&clock)?)
                .with_before_publish(move |owner: &HistoryMappingOwner| {
                    assert_eq!(live.get().map(Weak::strong_count), Some(1));
                    if withdraw {
                        assert_eq!(witness.get().map(Weak::strong_count), Some(1));
                        assert_eq!(owner.replace(None), Ok(()));
                    }
                }),
        );
        let expected: ProtectedReceiptAdmission = if withdraw {
            ProtectedReceiptAdmission::MappingWithdrawn
        } else {
            ProtectedReceiptAdmission::HistoryCommitted
        };
        let slot: &'static WorkerSlot = SLOTS.get(index).ok_or(Failure::Control)?;
        let claim: &'static ProcessAdmission = CLAIMS.get(index).ok_or(Failure::Control)?;
        let report: ManagedProtectedReport = exchange(
            &fixture,
            (ManagedWorker::new(slot), &provider, 0),
            claim,
            Some(&issuer),
            (None, |origin: &mut Arc<KeOrigin>| {
                assert!(origin.profile.get().is_some());
                assert!(original.set(Arc::downgrade(origin)).is_ok());
            }),
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)?;
        assert_eq!(original.get().map(Weak::strong_count), Some(0));
        assert!(matches!(claim.claim(), Err(Failure::ProcessUsed)));
        Ok(report)
    };
    let report: ManagedProtectedReport = run(0, false)?;
    let row: Snapshot = fixture.single_row()?;
    assert_publication(&row, &report)?;
    let refused: ManagedProtectedReport = run(1, true)?;
    assert!(refused.evidence().is_none() && fixture.single_row()? == row);
    Ok(())
}

/// Vary only one fact after an actual joined request. None of the
/// substitutions may advance the model or refresh its previous contributor.
/// # Errors
/// Preserve worker, mapping, snapshot and clock failures.
/// # Panics
/// Fail on a changed debit, acceptance of a substitute or loss of recovery.
#[test]
fn single_exchange_checks_original_authentication_after_worker_retirement() -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{ForeignReceipt, HistoryCommitted};
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let clock: Arc<HistoryClock> = history_clock()?;
    let issuer: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.single_mapping(&clock)?,
    ));
    let run = |change: fn(&mut KeOrigin) -> Result<(), Failure>,
               expected: ProtectedReceiptAdmission|
     -> Result<ManagedProtectedReport, Failure> {
        let challenge = |origin: &mut Arc<KeOrigin>| {
            assert_eq!(
                Arc::get_mut(origin)
                    .ok_or(Failure::Control)
                    .and_then(change),
                Ok(())
            );
        };
        exchange(
            &fixture,
            (&worker, &provider, 1),
            &ADMISSION,
            Some(&issuer),
            (None, challenge),
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)
    };
    let first: ManagedProtectedReport = run(|_| Ok(()), HistoryCommitted)?;
    let row: Snapshot = fixture.single_row()?;
    assert_publication(&row, &first)?;
    // Keep the identical original profile but detach the allocation identity.
    let detached: ManagedProtectedReport = run(
        |slot: &mut KeOrigin| {
            slot.profile.get().ok_or(Failure::Control)?;
            slot.identity = Arc::new(());
            Ok(())
        },
        ForeignReceipt,
    )?;
    assert!(detached.evidence().is_none() && fixture.single_row()? == row);
    // Same identity and provenance, a valid bracket ending one tick later.
    let shifted: ManagedProtectedReport = run(
        |slot: &mut KeOrigin| {
            let bracket: FullAuthenticationBracket = slot
                .profile
                .take()
                .and_then(|profile: StrictProfile| profile.full_authentication_bracket())
                .ok_or(Failure::Control)?;
            let [start, end]: [Instant; 2] = bracket.bounds();
            let later: Instant = end
                .checked_add(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?;
            let changed: FullAuthenticationBracket =
                FullAuthenticationBracket::within(start, later, start, Instant::now())
                    .ok_or(Failure::Deadline)?;
            slot.profile
                .set(StrictProfile::component_with_authentication_bracket(
                    changed,
                ))
                .map_err(|_: StrictProfile| Failure::Control)
        },
        ForeignReceipt,
    )?;
    assert!(shifted.evidence().is_none() && fixture.single_row()? == row);
    // Keep the genuine identity and remove only its profile.
    let missing: ManagedProtectedReport = run(
        |slot: &mut KeOrigin| slot.profile.take().ok_or(Failure::Control).map(drop),
        ForeignReceipt,
    )?;
    assert!(missing.evidence().is_none() && fixture.single_row()? == row);
    let fresh: ManagedProtectedReport = run(|_| Ok(()), HistoryCommitted)?;
    let current: Snapshot = fixture.single_row()?;
    assert_publication(&current, &fresh)?;
    assert_eq!((row.key.get(), current.key.get()), (1, 5));
    assert_publication(&row, &first)
}

/// Accept, withdraw after preparation and reissue through the same owner.
/// # Errors
/// Preserve failed joins, construction and checked clock arithmetic.
/// # Panics
/// Fail if a refusal changes the source, an older report changes or a new row uses a freshened age.
#[test]
fn single_exchange_commits_original_and_reissues() -> Result<(), Failure> {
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
    let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let count: Arc<AtomicUsize> = Arc::clone(&visits);
    let issuer: Arc<HistoryMappingOwner> = Arc::new(
        HistoryMappingOwner::new(label(INITIAL_REVISION)?, fixture.single_mapping(&clock)?)
            .with_before_publish(move |owner| {
                if count.fetch_add(1, Ordering::AcqRel) == 1 {
                    assert!(owner.replace(None).is_ok());
                }
            }),
    );
    let run = |close, expected| -> Result<ManagedProtectedReport, Failure> {
        single_job(
            &fixture,
            shared,
            &ADMISSION,
            Some(&issuer),
            close,
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)
    };
    let first: ManagedProtectedReport = run(None, ProtectedReceiptAdmission::HistoryCommitted)?;
    let original: Snapshot = fixture.single_row()?;
    assert_publication(&original, &first)?;
    let ManagedProtectedTerminal::Ordinary(receipt) = first.terminal() else {
        return Err(Failure::Control);
    };
    let assessment: ProtectedLeapAssessment = receipt.leap_assessment().ok_or(Failure::Control)?;
    assert_eq!(assessment.warning(), ProtectedLeapWarning::Silent);
    assert_eq!(assessment.day_end(), LeapAtDayEnd::AmbiguousDay);
    assert_eq!(assessment.exchange(), LeapEventKnowledge::NoEvents);
    let origin: Instant = receipt
        .committed_at()
        .checked_sub(Duration::from_nanos(original.admission.nanoseconds()))
        .ok_or(Failure::Deadline)?;
    assert!(fixture.origin_bracket.start <= origin && origin <= fixture.origin_bracket.end);
    assert_eq!(
        origin.checked_add(Duration::from_nanos(original.contributor.1.nanoseconds())),
        Some(receipt.received_at())
    );
    assert_eq!(
        origin.checked_add(Duration::from_nanos(original.contributor.2.nanoseconds())),
        receipt.received_at().checked_add(RECEIVE_LIMIT)
    );
    let [send, _, receive] = receipt.application_clock_captures();
    let wall: i128 = numerics_tests::ntp_nanoseconds(send.utc())?
        + numerics_tests::ntp_nanoseconds(receive.utc())?;
    let [t2, t3] = SINGLE_STAMPS;
    assert_eq!(
        original.phase,
        1_000_000_000 * (ERA * 2 + i128::from(t2) + i128::from(t3)) - (1_i128 << 32) * wall
    );
    let refused: ManagedProtectedReport = run(None, ProtectedReceiptAdmission::MappingWithdrawn)?;
    assert!(refused.evidence().is_none() && original == fixture.single_row()?);
    issuer
        .replace(Some(fixture.single_mapping(&clock)?))
        .map_err(|_| Failure::Control)?;
    let fresh: ManagedProtectedReport = run(
        Some(RECEIVE_LIMIT),
        ProtectedReceiptAdmission::HistoryCommitted,
    )?;
    let current: Snapshot = fixture.single_row()?;
    assert_publication(&current, &fresh)?;
    assert_eq!(visits.load(Ordering::Acquire), 3);
    assert_eq!((original.key.get(), current.key.get()), (1, 3));
    assert!(
        current.admission == current.contributor.2
            && current.contributor.1 > original.contributor.1
    );
    assert_publication(&original, &first)?;
    drop(worker);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    Ok(())
}

/// Send the same authenticated, silent reply through both sides of one
/// independent calendar edge. Reacquisition must use another real request.
/// # Errors
/// Preserve invalid mapping, loopback, clock and publication failures.
/// # Panics
/// A guarded job must leave the prior row and its freshness untouched.
fn check_event_edge(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    calendar: LeapKnowledge<'static>,
    event: u64,
) -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{HistoryCalendar, HistoryCommitted};
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(slot);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let issue = |start: u64, edge: i128| -> Result<Arc<HistoryClock>, Failure> {
        let exchange: ExperimentalProfile = ExperimentalProfile::new(
            start,
            6_000_000_000,
            super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
        )
        .map_err(|_| Failure::Control)?;
        clock_for_interval(INITIAL_REVISION, calendar, exchange, edge)
    };
    let run = |clock: &Arc<HistoryClock>,
               expected: ProtectedReceiptAdmission|
     -> Result<ManagedProtectedReport, Failure> {
        let issuer: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
            label(INITIAL_REVISION)?,
            fixture.single_mapping(clock)?,
        ));
        single_job(
            &fixture,
            ReusableTrialWorker {
                worker: &worker,
                provider: &provider,
            },
            admission,
            Some(&issuer),
            None,
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)
    };
    let after: u64 = event.checked_add(121).ok_or(Failure::Control)?;
    let at: i128 = i128::from(event) << 32;
    let healthy: Arc<HistoryClock> = issue(after, at + 1)?;
    let first: ManagedProtectedReport = run(&healthy, HistoryCommitted)?;
    let row: Snapshot = fixture.single_row()?;
    assert_publication(&row, &first)?;
    // First touch the exchange itself, then change only the outer guard
    // by one Q32 tick, leaving all peer and local exchange dates intact.
    for touching in [issue(event, at)?, issue(after, at)?] {
        assert!(!touching.exchange().crosses_leap_boundary());
        let refused: ManagedProtectedReport = run(&touching, HistoryCalendar)?;
        assert!(refused.evidence().is_none() && fixture.single_row()? == row);
    }
    let foreign: Arc<HistoryClock> = issue(after, at)?;
    assert!(matches!(
        fixture
            .single_mapping(&healthy)?
            .redeclare(|declaration: &mut HistoryDeclaration| declaration.clock = foreign),
        Err(HistoryCalendar)
    ));
    let fresh: ManagedProtectedReport = run(&healthy, HistoryCommitted)?;
    let later: Snapshot = fixture.single_row()?;
    assert_publication(&later, &fresh)?;
    assert_eq!((row.key.get(), later.key.get()), (1, 4));
    assert!(later.contributor.1 > row.contributor.1);
    Ok(())
}

/// Declare the bundled event and a distinct clean chart on the same ledger.
/// The timing and revision are controlled independently of the sealed packets.
/// # Errors
/// Preserve unsupported dates and the actual policy transition refusal.
pub(super) fn after_event(
    authority: &crate::SourcePolicyAuthority,
    prior: &Arc<HistoryClock>,
    through: Instant,
    revision: u64,
) -> Result<Arc<HistoryClock>, ProtectedReceiptAdmission> {
    use ProtectedReceiptAdmission::HistoryCalendar;
    let data: LeapKnowledge<'static> =
        time_domain::bundled_leap_knowledge().map_err(|_| HistoryCalendar)?;
    guarded_successor(authority, prior, through, revision, data, 3_692_217_600)
}

/// Exercise a second independent guard with one possible month boundary,
/// after the 2017 transition. Keep the bundled past and deliberately remove
/// future knowledge for 1 March only. No peer announces this event.
/// # Errors
/// Preserve fixture construction and actual retirement refusals.
pub(super) fn next_guard(
    authority: &crate::SourcePolicyAuthority,
    prior: &Arc<HistoryClock>,
    through: Instant,
) -> Result<Arc<HistoryClock>, ProtectedReceiptAdmission> {
    use ProtectedReceiptAdmission::HistoryCalendar;
    const MARCH: u64 = 3_697_315_200;
    let records: &'static [(u64, i32)] = time_domain::bundled_leap_knowledge()
        .map_err(|_| HistoryCalendar)?
        .records();
    let data: LeapKnowledge<'static> = LeapKnowledge::new(
        records,
        LeapHistoryBefore::new(MARCH).map_err(|_| HistoryCalendar)?,
        None,
        Some(time_domain::LeapContinuousFrom::new(MARCH + 86_400).map_err(|_| HistoryCalendar)?),
        LeapDataIdentity::new(2, [3; 32], [4; 32]).map_err(|_| HistoryCalendar)?,
    )
    .map_err(|_| HistoryCalendar)?;
    guarded_successor(authority, prior, through, 48, data, MARCH)
}

/// Advance just the mapping revision on the actual incoming clock frame.
/// # Errors
/// Reject invalid spans, identities and unsupported event transitions.
fn guarded_successor(
    authority: &crate::SourcePolicyAuthority,
    prior: &Arc<HistoryClock>,
    through: Instant,
    revision: u64,
    data: LeapKnowledge<'static>,
    boundary: u64,
) -> Result<Arc<HistoryClock>, ProtectedReceiptAdmission> {
    use ProtectedReceiptAdmission::HistoryCalendar;
    let at: i128 = i128::from(boundary) << 32;
    let exchange: ExperimentalProfile = ExperimentalProfile::new(
        boundary.checked_add(121).ok_or(HistoryCalendar)?,
        6_000_000_000,
        super::LOOPBACK_MEASUREMENT_ALLOWANCE_NS,
    )
    .map_err(|_| HistoryCalendar)?;
    let frames: time_core::FixtureChartFrames = prior.reference.frames();
    let updated: time_core::FixtureChartFrames = time_core::FixtureChartFrames::new(
        frames.source_frame(),
        NonZeroU64::new(revision).ok_or(HistoryCalendar)?,
        frames.target_frame(),
        frames.target_generation(),
    )
    .map_err(|_| HistoryCalendar)?;
    let next: Arc<HistoryClock> =
        clock_in_frames(updated, data, exchange, at + 1).map_err(|_| HistoryCalendar)?;
    let span: EraWindow =
        EraWindow::new(at, (6_000_000_121_i128 << 32) - 1).map_err(|_| HistoryCalendar)?;
    let scope: LeapDateScope = LeapDateScope::new(span).map_err(|_| HistoryCalendar)?;
    let independent: LeapContext<'static> =
        LeapContext::new(data, span, scope).map_err(|_| HistoryCalendar)?;
    prior.retire_at_event(authority, &independent, span.earliest(), through, next)
}

/// Withdraw the old chart between Core preparation and the actual publication.
/// # Errors
/// Preserve worker, supplier, timing and retained history failures.
/// # Panics
/// A delayed completion, wrong revision or equal-label chart cannot refresh a row.
#[test]
fn single_exchange_retires_calendar_before_commit() -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{HistoryCalendar, HistoryCommitted};
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Arc<Fixture> = Arc::new(Fixture::new()?);
    let old: Arc<HistoryClock> = history_clock()?;
    let next: Arc<OnceLock<Arc<HistoryClock>>> = Arc::new(OnceLock::new());
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let run = |owner: HistoryMappingOwner,
               expected: ProtectedReceiptAdmission|
     -> Result<ManagedProtectedReport, Failure> {
        single_job(
            &fixture,
            ReusableTrialWorker {
                worker: &worker,
                provider: &provider,
            },
            &ADMISSION,
            Some(&Arc::new(owner)),
            None,
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)
    };
    let issue =
        |chart: &Arc<HistoryClock>, revision: u64| -> Result<HistoryMappingOwner, Failure> {
            Ok(HistoryMappingOwner::new(
                label(revision)?,
                fixture.single_mapping(chart)?,
            ))
        };
    let first: ManagedProtectedReport = run(issue(&old, 23)?, HistoryCommitted)?;
    let row: Snapshot = fixture.single_row()?;
    assert_publication(&row, &first)?;
    let installed: Arc<Fixture> = Arc::clone(&fixture);
    let prior: Arc<HistoryClock> = Arc::clone(&old);
    let issued: Arc<OnceLock<Arc<HistoryClock>>> = Arc::clone(&next);
    let delayed: HistoryMappingOwner =
        issue(&old, 23)?.with_before_publish(move |_: &HistoryMappingOwner| {
            let clock: Result<Arc<HistoryClock>, ProtectedReceiptAdmission> =
                after_event(&installed.installed.authority, &prior, Instant::now(), 24);
            assert!(clock.is_ok_and(|new: Arc<HistoryClock>| issued.set(new).is_ok()));
        });
    assert!(run(delayed, HistoryCalendar)?.evidence().is_none());
    let fresh: &Arc<HistoryClock> = next.get().ok_or(Failure::Control)?;
    let other: Arc<HistoryClock> = clock_for_interval(
        24,
        time_domain::bundled_leap_knowledge().map_err(|_| Failure::Control)?,
        fresh.profile,
        fresh.calendar().protection().dates().earliest().ticks(),
    )?;
    for rejected in [issue(&old, 23)?, issue(fresh, 23)?, issue(&other, 24)?] {
        assert!(run(rejected, HistoryCalendar)?.evidence().is_none());
        assert!(fixture.single_row()? == row);
    }
    let resumed: ManagedProtectedReport = run(issue(fresh, 24)?, HistoryCommitted)?;
    let current: Snapshot = fixture.single_row()?;
    assert_publication(&current, &resumed)?;
    assert_eq!((row.key.get(), current.key.get()), (1, 6));
    assert_eq!(current.context.mapping_generation().get(), 24);
    assert!(current.contributor.1 > row.contributor.1);

    // Even the right chart and revision cannot admit a protected send.
    // Bound the guard to this independent fixture's entire lease lifetime.
    let guarded: Fixture = Fixture::new()?;
    let chart: Arc<HistoryClock> =
        after_event(&guarded.installed.authority, &old, guarded.mapping_end, 24)
            .map_err(|_| Failure::Control)?;
    let lease: HistoryMappingOwner =
        HistoryMappingOwner::new(label(24)?, guarded.single_mapping(&chart)?);
    let held: ManagedProtectedReport = single_job(
        &guarded,
        ReusableTrialWorker {
            worker: &worker,
            provider: &provider,
        },
        &ADMISSION,
        Some(&Arc::new(lease)),
        None,
        Some(HistoryCalendar),
        LoopbackSuccessor::ApplyOrdinary.first_reply(),
    )?
    .ok_or(Failure::Control)?;
    assert!(held.evidence().is_none() && guarded.single_row().is_err());
    Ok(())
}

/// Exercise the last positive event in the reviewed release ledger.
/// # Errors
/// Preserve ledger admission and actual worker failures.
#[test]
fn single_exchange_guards_bundled_event() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    check_event_edge(
        &SLOT,
        &ADMISSION,
        time_domain::bundled_leap_knowledge().map_err(|_| Failure::Control)?,
        3_692_217_600,
    )
}

/// Only 1 March 2017 is uncovered. A later continuous rule cannot fill the gap.
/// # Errors
/// Preserve ledger admission and actual worker failures.
#[test]
fn single_exchange_guards_possible_month_start() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    const MARCH: u64 = 3_697_315_200;
    let calendar: LeapKnowledge<'static> = LeapKnowledge::new(
        &[(2_272_060_800, 10)],
        LeapHistoryBefore::new(MARCH).map_err(|_| Failure::Control)?,
        None,
        Some(time_domain::LeapContinuousFrom::new(MARCH + 86_400).map_err(|_| Failure::Control)?),
        LeapDataIdentity::new(2, [3; 32], [4; 32]).map_err(|_| Failure::Control)?,
    )
    .map_err(|_| Failure::Control)?;
    check_event_edge(&SLOT, &ADMISSION, calendar, MARCH)
}

/// Keep one chart through a healthy commit, a foreign interval answer
/// with identical date and dataset labels, and a fresh valid job.
/// # Errors
/// Propagate invalid leases, execution and independent history failures.
/// # Panics
/// Calendar substitution must leave every prior row and time unchanged.
#[test]
fn single_exchange_rejects_changed_calendar_on_same_chart() -> Result<(), Failure> {
    use ProtectedReceiptAdmission::{HistoryCalendar, HistoryCommitted};
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let clock: Arc<HistoryClock> = history_clock()?;
    let run = |history_before, expected| -> Result<ManagedProtectedReport, Failure> {
        let calendar: LeapContext<'static> = LeapContext::new(
            ledger(false, history_before, 1)?,
            clock.profile.dates(),
            clock.calendar().protection(),
        )
        .map_err(|_| Failure::Control)?;
        let mapping: HistoryMapping = mapping_with_calendar(
            fixture.single_bounds(),
            Arc::clone(&clock),
            RECEIVE_LIMIT,
            SINGLE_STAMPS,
            &calendar,
        )?;
        let issuer: Arc<HistoryMappingOwner> =
            Arc::new(HistoryMappingOwner::new(label(INITIAL_REVISION)?, mapping));
        single_job(
            &fixture,
            ReusableTrialWorker {
                worker: &worker,
                provider: &provider,
            },
            &ADMISSION,
            Some(&issuer),
            None,
            Some(expected),
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )?
        .ok_or(Failure::Control)
    };
    let first: ManagedProtectedReport = run(6_000_000_001, HistoryCommitted)?;
    let original: Snapshot = fixture.single_row()?;
    assert_publication(&original, &first)?;
    let refused: ManagedProtectedReport = run(6_000_000_000, HistoryCalendar)?;
    assert!(refused.evidence().is_none() && fixture.single_row()? == original);
    // All answers over these dates match, but the independent coverage end differs.
    let later: ManagedProtectedReport = run(6_000_000_002, HistoryCalendar)?;
    assert!(later.evidence().is_none() && fixture.single_row()? == original);
    let foreign: Arc<HistoryClock> = uncovered_clock()?;
    assert!(matches!(
        fixture
            .single_mapping(&clock)?
            .redeclare(|declaration: &mut HistoryDeclaration| {
                declaration.clock = foreign;
            }),
        Err(HistoryCalendar)
    ));
    let fresh: ManagedProtectedReport = run(6_000_000_001, HistoryCommitted)?;
    let current: Snapshot = fixture.single_row()?;
    assert_publication(&current, &fresh)?;
    assert_eq!((original.key.get(), current.key.get()), (1, 4));
    Ok(())
}

/// Keep the same folded T2/T3, original source, calendar and worker through
/// a silent success, a conflicting deletion warning and fresh recovery.
/// # Errors
/// Reject invalid setup, missing report facts or a failed probe write.
/// # Panics
/// A conflicting alert cannot substitute a row or advance its freshness.
#[test]
fn single_exchange_reports_original_calendar() -> Result<(), Failure> {
    use crate::nts_ke_experiment::response::fixtures::{
        LOOPBACK_DELETION_QUALITY_REPLY as DELETION, LOOPBACK_FIRST_QUALITY_REPLY as SILENT,
    };
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let shared: ReusableTrialWorker<'_> = ReusableTrialWorker {
        worker: &worker,
        provider: &provider,
    };
    // T3 falls mid-month on 11 May 2063. The exchange support extends
    // one second beyond event coverage without reaching a possible event.
    let mapping: HistoryMapping = mapping_for_claims(
        fixture.single_bounds(),
        uncovered_clock()?,
        RECEIVE_LIMIT,
        [SINGLE_STAMPS[1]; 2],
    )?;
    let issuer: Arc<HistoryMappingOwner> =
        Arc::new(HistoryMappingOwner::new(label(INITIAL_REVISION)?, mapping));
    let run = |reply, expected| -> Result<ManagedProtectedReport, Failure> {
        single_job(
            &fixture,
            shared,
            &ADMISSION,
            Some(&issuer),
            None,
            Some(expected),
            reply,
        )?
        .ok_or(Failure::Control)
    };
    assert_eq!((SILENT.len(), DELETION.len()), (156, 140));
    let first: ManagedProtectedReport = run(SILENT, ProtectedReceiptAdmission::HistoryCommitted)?;
    let original: Snapshot = fixture.single_row()?;
    assert_publication(&original, &first)?;
    let refused: ManagedProtectedReport = run(
        DELETION,
        ProtectedReceiptAdmission::HistoryLeapConflict { contributor: 0 },
    )?;
    assert!(original == fixture.single_row()?);
    let fresh: ManagedProtectedReport = run(SILENT, ProtectedReceiptAdmission::HistoryCommitted)?;
    let current: Snapshot = fixture.single_row()?;
    assert_publication(&current, &fresh)?;
    assert_eq!((original.key.get(), current.key.get()), (1, 3));
    assert!(current.contributor.1 > original.contributor.1);
    issuer.replace(None).map_err(|_| Failure::Control)?;
    for (report, li) in [(first, 0), (refused, 2), (fresh, 0)] {
        let ManagedProtectedTerminal::Ordinary(receipt) = report.terminal() else {
            return Err(Failure::Control);
        };
        assert_eq!(receipt.leap_indicator(), li);
        assert_eq!(
            receipt
                .peer_timestamps()
                .map(|stamp: ntp_wire::NtpTimestamp| stamp.bits()),
            SINGLE_STAMPS
        );
        let (status, cause, rows, facts): (ExitCode, &str, u8, &str) = if li == 0 {
            let value: ProtectedLeapAssessment =
                receipt.leap_assessment().ok_or(Failure::Control)?;
            assert_eq!(value.warning(), ProtectedLeapWarning::Silent);
            assert_eq!(value.day_end(), LeapAtDayEnd::NoEvent);
            assert_eq!(value.exchange(), LeapEventKnowledge::Unknown);
            (
                ExitCode::SUCCESS,
                "history-committed",
                1,
                "warning=silent day_end=no-event exchange=unknown",
            )
        } else {
            assert_eq!(receipt.leap_assessment(), None);
            (
                ExitCode::FAILURE,
                "leap-conflict",
                0,
                "warning=absent day_end=absent exchange=absent",
            )
        };
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let code: ExitCode = output::write_managed(&Ok(report), &mut stdout, &mut stderr)
            .map_err(|_| Failure::Control)?;
        assert_eq!(code, status);
        assert_eq!(stderr, b"");
        assert_eq!(stdout, format!("scope=engine-ke-managed-utc eligible=0 fresh_sync=0 outcome=ordinary cause={cause} authenticated=1 history_rows={rows} attempted_sends=1 fully_submitted_sends=1 li={li} {facts} power=no-event native_cleanup_qualified=0\n").as_bytes());
    }
    drop(worker);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    Ok(())
}

/// Cross a complete single exchange with the pair selection and refuse a late close.
/// # Errors
/// Preserve real acquisition, timing and publication failures.
/// # Panics
/// Refusals must retain the original row, freshness and provider custody.
#[test]
fn single_exchange_rejects_crossed_plan_and_late_authority() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let worker: ManagedWorker = ManagedWorker::new(&SLOT);
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let shared: ReusableTrialWorker<'_> = ReusableTrialWorker {
        worker: &worker,
        provider: &provider,
    };
    let issuer: Arc<HistoryMappingOwner> = Arc::new(HistoryMappingOwner::new(
        label(INITIAL_REVISION)?,
        fixture.single_mapping(&history_clock()?)?,
    ));
    let run = |mapping, close, expected| {
        single_job(
            &fixture,
            shared,
            &ADMISSION,
            mapping,
            close,
            expected,
            LoopbackSuccessor::ApplyOrdinary.first_reply(),
        )
    };
    let first: ManagedProtectedReport = run(
        Some(&issuer),
        None,
        Some(ProtectedReceiptAdmission::HistoryCommitted),
    )?
    .ok_or(Failure::Control)?;
    let before: Snapshot = fixture.single_row()?;
    assert!(run(Some(&issuer), None, None)?.is_none());
    assert!(fixture.single_row()? == before);
    assert!(
        run(
            None,
            None,
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        )?
        .is_some()
    );
    assert!(fixture.single_row()? == before);
    let late: Duration = RECEIVE_LIMIT
        .checked_add(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    assert!(
        run(
            Some(&issuer),
            Some(late),
            Some(ProtectedReceiptAdmission::ReceiptAge)
        )?
        .is_some()
    );
    assert!(fixture.single_row()? == before);
    assert_publication(&before, &first)?;
    drop(worker);
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    Ok(())
}

/// Result from the selected managed mode, before any sink access.
type ProbeOutcome = Result<ManagedProtectedReport, SourceProtectedProbeFailure>;

/// Return the actual peer observation alongside the independent worker outcome.
type ProbeExchange = (ProbeOutcome, LoopbackPeerLeg<Instant>);

/// Build only CLI atoms, leaving all destination and policy checks to the probe.
pub(super) fn probe_arguments(udp: &str) -> [OsString; 4] {
    [
        "--managed-protected-utc",
        "127.0.0.1:4460",
        "Time.Example",
        udp,
    ]
    .map(OsString::from)
}

/// Neither a rejected request nor either older mode may install the permanent root.
/// # Errors
/// Preserve a missing refusal or an unexpected diagnostic failure.
/// # Panics
/// Fail if the probe changes an older form, installs or submits before full admission.
fn reject(args: Vec<OsString>, expected: Option<(&str, &str)>) -> Result<(), Failure> {
    let mut values: std::iter::Peekable<std::vec::IntoIter<OsString>> =
        args.clone().into_iter().peekable();
    let installed: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let mut series: Vec<OsString> = args.clone();
    if expected.is_some() {
        series[0] = "--managed-protected-utc-series".into();
    }
    let mut longer: std::iter::Peekable<std::vec::IntoIter<OsString>> =
        series.clone().into_iter().peekable();
    let observed: Option<Result<crate::ManagedProtectedSeriesReport, SourceProtectedProbeFailure>> =
        selected_series_probe(
            &mut longer,
            |_| {
                installed.set(true);
                Err(SourcePolicyError::AlreadyInstalled)
            },
            |_, _, _| {
                Err(SourceProtectedProbeFailure::from_run_failure(
                    super::RunFailed::CallerContext,
                ))
            },
        );
    let result: Option<ProbeOutcome> = selected_probe(
        &mut values,
        |_| {
            installed.set(true);
            Err(SourcePolicyError::AlreadyInstalled)
        },
        |_, _, _| {
            Err(SourceProtectedProbeFailure::from_run_failure(
                super::RunFailed::CallerContext,
            ))
        },
    );
    assert!(!installed.get());
    let Some(labels) = expected else {
        assert!(observed.is_none() && longer.eq(series));
        assert!(result.is_none() && values.eq(args));
        return Ok(());
    };
    let outcome: ProbeOutcome = result.ok_or(Failure::Control)?;
    let error: &SourceProtectedProbeFailure = outcome.as_ref().err().ok_or(Failure::Control)?;
    assert_eq!(error.labels(), labels);
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: ExitCode =
        output::write_managed(&outcome, &mut stdout, &mut stderr).map_err(|_| Failure::Control)?;
    assert_eq!(
        code,
        if labels.1 == "arguments" {
            ExitCode::from(2)
        } else {
            ExitCode::FAILURE
        }
    );
    assert!(stdout.is_empty() && !stderr.is_empty() && stderr.len() <= 384);
    let second: Result<crate::ManagedProtectedSeriesReport, SourceProtectedProbeFailure> =
        observed.ok_or(Failure::Control)?;
    let mut diagnostic: Vec<u8> = Vec::new();
    assert_eq!(
        output::write_series(&second, &mut stdout, &mut diagnostic)
            .map_err(|_| Failure::Control)?,
        code
    );
    assert!(stdout.is_empty() && stderr == diagnostic);
    assert!(
        !stderr
            .windows(4)
            .any(|chunk| chunk == b"127." || chunk == b"Time")
    );
    Ok(())
}

/// Run both probe selectors against malformed, legacy and reentrant calls.
/// # Errors
/// Preserve setup or refusal projection failures.
/// # Panics
/// Reject selection of the three-request path for a single-request invocation.
#[test]
fn probe_rejects_invalid_inputs_before_installation() -> Result<(), Failure> {
    let valid: Vec<OsString> = probe_arguments("127.0.0.1:123").into();
    let mut single: std::iter::Peekable<std::vec::IntoIter<OsString>> =
        valid.clone().into_iter().peekable();
    assert!(
        selected_series_probe(
            &mut single,
            crate::source_policy::isolated_authority,
            |_, _, _| Err(SourceProtectedProbeFailure::from_run_failure(
                super::RunFailed::CallerContext
            ))
        )
        .is_none()
    );
    assert!(single.eq(valid.clone()));
    reject(valid[1..3].to_vec(), None)?;
    let mut legacy: Vec<OsString> = valid[1..3].to_vec();
    legacy.push("--protected-datagram".into());
    reject(legacy, None)?;
    let invalid: Option<(&str, &str)> = Some(("admission", "arguments"));
    for (slot, value) in [
        (1, "192.0.2.1:4460"),
        (2, "invalid name"),
        (3, "127.0.0.1:0"),
        (3, "127.0.0.2:123"),
        (3, "[::1]:123"),
        (3, "192.0.2.1:123"),
    ] {
        let mut bad: Vec<OsString> = valid.clone();
        bad[slot] = value.into();
        reject(bad, invalid)?;
    }
    for slot in [1, 3] {
        let mut bad: Vec<OsString> = valid.clone();
        bad[1] = "[::1]:4460".into();
        bad[3] = "[::1]:123".into();
        bad[slot] = "[::1%0]:123".into();
        reject(bad, invalid)?;
    }
    reject(valid[..3].to_vec(), invalid)?;
    let mut extra: Vec<OsString> = valid.clone();
    extra.push("extra".into());
    reject(extra, invalid)?;
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|_| Failure::Control)?;
    let _entered: tokio::runtime::EnterGuard<'_> = runtime.enter();
    reject(valid, Some(("caller-context", "entered-runtime")))
}

/// A failed observer close alone must override an otherwise successful probe.
/// # Errors
/// Preserve either exchange failure.
/// # Panics
/// Check that only observer failure changes the diagnostic exit.
#[test]
fn probe_observes_single_exchange_and_original_admission() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let (success, clean): (ExitCode, Vec<u8>) =
        ordinary_probe(&SLOTS[0], &CLAIMS[0], Ok(()), false)?;
    assert_eq!(success, ExitCode::SUCCESS);
    assert_eq!(clean, b"");
    let (failed, diagnostic): (ExitCode, Vec<u8>) =
        ordinary_probe(&SLOTS[1], &CLAIMS[1], Err(std::num::NonZeroU32::MIN), false)?;
    assert_eq!(failed, ExitCode::FAILURE);
    assert_eq!(
        diagnostic,
        b"scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-cleanup stop_failed=0 unregistration_failed=1\n"
    );
    Ok(())
}

/// Deliver a resume after receiving but before retirement of the real binding.
/// # Errors
/// Preserve setup, observer, command and peer failures.
/// # Panics
/// A historical ordinary packet cannot make an invalidated invocation succeed.
#[test]
fn probe_preserves_late_resume() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let (status, diagnostic): (ExitCode, Vec<u8>) = ordinary_probe(&SLOT, &CLAIM, Ok(()), true)?;
    assert_eq!(status, ExitCode::FAILURE);
    assert_eq!(diagnostic, b"");
    Ok(())
}

/// Confirm the selected probe installed the intended KE and UDP targets.
/// # Panics
/// Refuse a different transport endpoint, scale or checked identity.
pub(super) fn assert_probe_target(
    authority: &crate::SourcePolicyAuthority,
    expected: &crate::SourceConfigurationSnapshot,
    remote: SocketAddr,
) {
    assert_eq!(expected.declared_scale(), SourceScale::UnsmearedUtc);
    assert_eq!(expected.addresses().len(), 1);
    assert!(expected.addresses().allows(remote));
    assert!(
        authority
            .authorize_protected_ke(expected)
            .is_ok_and(|selected| {
                let target: &crate::KePreviewTarget = selected.definition().target();
                target.identity() == "Time.Example"
                    && target.peer().port() == 4460
                    && target.peer().ip() == remote.ip()
            })
    );
}

/// Compare the worker's original exchange, cookie and work receipts with the
/// three requests witnessed by the peer. A delayed reply spends one more
/// receive attempt, one frame and 140 bytes, without a new request.
/// # Errors
/// Refuse a truncated series or a terminal control.
/// # Panics
/// Require the original association, distinct operations and ordered endpoints.
fn check_udp_series(
    report: &crate::ManagedProtectedSeriesReport,
    legs: &[LoopbackPeerLeg<Instant>; 3],
    delayed: bool,
    close_error: Option<std::num::NonZeroU32>,
) -> Result<(), Failure> {
    let ManagedProtectedTerminal::Ordinary(last) = report.terminal() else {
        return Err(Failure::Control);
    };
    let first: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    let middle: &ManagedProtectedReceipt = report.middle().ok_or(Failure::Control)?;
    assert!(
        !first.same_exchange(middle) && !first.same_exchange(last) && !middle.same_exchange(last)
    );
    assert!(first.committed_at() <= legs[1].received);
    assert!(middle.committed_at() <= legs[2].received);
    for ((packet, kept), leg) in [(first, 1), (middle, 1), (last, 0)].into_iter().zip(legs) {
        assert!(packet.same_invocation(last) && packet.same_ke_association(last));
        assert!(
            packet
                .configuration()
                .same_configuration(report.configuration())
        );
        let receipt: crate::nts_ke_experiment::association::ledger::Receipt =
            packet.original_worker_history().history().receipt();
        assert_eq!(receipt.cookie_counts(), (1, kept));
        assert_eq!(packet.local_endpoint(), leg.client_endpoint);
        assert_eq!(packet.peer_endpoint(), leg.peer_endpoint);
        assert!(leg.received <= leg.sending && leg.sending <= packet.received_at());
    }
    assert_eq!(report.power_unregistration_error(), close_error);
    let (attempts, submitted, remaining): (usize, usize, usize) = report.driver_work();
    assert_eq!((attempts, submitted), (3, 3));
    assert!(remaining <= if delayed { 54 } else { 55 });
    let work: (usize, usize, usize) = if delayed {
        (29, 28, 130_512)
    } else {
        (29, 29, 130_652)
    };
    assert_eq!(report.remaining_association_work(), Some(work));
    Ok(())
}

/// Drive the actual series selector over the loopback transport with controlled
/// KE and clock inputs. Join both owners before checking for extra requests.
/// # Errors
/// Preserve peer, collection, admission, numerical and output failures.
/// # Panics
/// Only a mapped uninterrupted series may supply three rows and freshness.
#[test]
fn probe_three_authenticated_datagrams_publish_one_ordered_fit() -> Result<(), Failure> {
    use super::history_worker::{SeriesTrial, probe_udp, series_output};
    /// Original caller outcome before the diagnostic read.
    type Report = Result<crate::ManagedProtectedSeriesReport, SourceProtectedProbeFailure>;
    /// The peer's three independently observed requests.
    type Legs = [LoopbackPeerLeg<Instant>; 3];
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    let cases: [(SeriesTrial, bool, &str, usize, ExitCode); 4] = [
        (
            SeriesTrial::Healthy,
            false,
            "history-committed",
            3,
            ExitCode::SUCCESS,
        ),
        (
            SeriesTrial::Healthy,
            true,
            "history-committed",
            3,
            ExitCode::SUCCESS,
        ),
        (
            SeriesTrial::Unmapped,
            false,
            "mapping-unavailable",
            0,
            ExitCode::SUCCESS,
        ),
        (
            SeriesTrial::Resume,
            false,
            "power-invalidated",
            0,
            ExitCode::FAILURE,
        ),
    ];
    for (((trial, delayed, label, rows, exit), slot), claim) in
        cases.into_iter().zip(&SLOTS).zip(&CLAIMS)
    {
        let (socket, remote): (UdpSocket, SocketAddr) = bind_managed_loopback_peer()?;
        let mut args: [OsString; 4] = probe_arguments(&remote.to_string());
        args[0] = "--managed-protected-utc-series".into();
        let start: Instant = Instant::now();
        let (result, seen): (Report, Legs) =
            std::thread::scope(|scope| -> Result<(Report, Legs), Failure> {
                let peer: std::thread::ScopedJoinHandle<'_, Result<Legs, Failure>> =
                    std::thread::Builder::new()
                        .spawn_scoped(scope, || serve_series(&socket, delayed))
                        .map_err(|_| Failure::Control)?;
                let result: Report = selected_series_probe(
                    &mut args.into_iter().peekable(),
                    crate::source_policy::isolated_authority,
                    |authority, expected, cutoff| {
                        assert_probe_target(authority, expected, remote);
                        probe_udp(
                            authority,
                            AcquisitionTarget::Direct(expected),
                            (start..=Instant::now(), start, cutoff),
                            remote,
                            (slot, claim),
                            trial,
                            None,
                        )
                    },
                )
                .ok_or(Failure::Control)?;
                Ok((result, peer.join().map_err(|_| Failure::Control)??))
            })?;
        socket.set_nonblocking(true).map_err(|_| Failure::Control)?;
        assert!(
            socket
                .recv_from(&mut [0; 1])
                .is_err_and(|error| error.kind() == std::io::ErrorKind::WouldBlock)
        );
        let (status, record, diagnostic): (ExitCode, String, String) = series_output(&result)?;
        assert_eq!(diagnostic, "");
        assert_eq!(status, exit, "{trial:?} delayed={delayed} {record}");
        let complete: u8 = u8::from(exit == ExitCode::SUCCESS);
        let expected: String = format!(
            "cause={label} authenticated=1 history_rows={rows} attempted_sends=3 \
             fully_submitted_sends=3 first={label} middle={label} complete={complete}"
        );
        assert!(record.contains(&expected), "{record}");
        let report: crate::ManagedProtectedSeriesReport = result.map_err(|_| Failure::Control)?;
        let (power, suffix): (ManagedPowerObservation, &str) = if trial == SeriesTrial::Resume {
            (ManagedPowerObservation::Invalidated, "invalidated")
        } else {
            (ManagedPowerObservation::NoEventObserved, "no-event")
        };
        assert_eq!(report.power_observation(), Some(power));
        assert!(record.ends_with(&format!(" power={suffix} native_cleanup_qualified=0\n")));
        check_udp_series(&report, &seen, delayed, None)?;
    }
    Ok(())
}

/// Keep the peer and its controlled mapping live through the exact synchronous return.
/// # Errors
/// Preserve peer or worker setup failures.
/// # Panics
/// Require the independent cutoff and original borrowed policy at worker entry.
fn scheduled_fit(
    fixture: &Fixture,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    window: Range<Instant>,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    close_error: Option<std::num::NonZeroU32>,
) -> Result<[LoopbackPeerLeg<Instant>; 3], Failure> {
    use super::history_worker::{SeriesTrial, probe_udp};

    let policy: &LoopbackSource = &fixture.installed;
    std::thread::scope(|scope| {
        let peer: std::thread::ScopedJoinHandle<
            '_,
            Result<[LoopbackPeerLeg<Instant>; 3], Failure>,
        > = std::thread::Builder::new()
            .spawn_scoped(scope, || serve_series(&fixture.socket, true))
            .map_err(|_| Failure::Control)?;
        let status: CadenceTrigger =
            driver.trigger_series_for_test(clock, &policy.authority, |owner, definition, limit| {
                let installed: &crate::SourcePolicyAuthority = &policy.authority;
                assert!(std::ptr::eq(owner, installed));
                assert!(definition.same_configuration(&policy.expected));
                assert_eq!(limit, window.end);
                probe_udp(
                    owner,
                    AcquisitionTarget::Direct(definition),
                    (
                        fixture.origin_bracket.start..=fixture.origin_bracket.end,
                        window.start,
                        limit,
                    ),
                    fixture.remote,
                    owners,
                    SeriesTrial::Healthy,
                    close_error,
                )
            });
        assert_eq!(status, CadenceTrigger::Claimed);
        peer.join().map_err(|_| Failure::Control)?
    })
}

/// Keep the actual issuer alive with its driver and original update.
type Schedule<'a> = (CadencePolicyIssuer, ControlledCadence<'a>, CadenceUpdate);

/// The fixture installs exactly the requested schedule. Never derive the
/// worker cutoff from its outer period or from a fresh invocation instant.
/// # Errors
/// Preserve any issuer, clock, save or activation refusal.
/// # Panics
/// Reject an unearned claim or a lost installation identity.
fn scheduled<'a>(
    source: &'a crate::SourceHandle,
    expected: &'a crate::SourceConfigurationSnapshot,
    controls: &'a crate::ControlSchedule,
    clock: &ControlledCadenceClock,
    window: Range<Instant>,
) -> Result<Schedule<'a>, Failure> {
    scheduled_period(
        source,
        expected,
        controls,
        clock,
        window,
        Duration::from_secs(120),
    )
}

/// Supply one explicit interval without changing the work cutoff.
/// # Errors
/// Preserve timing, issuance and activation refusal.
/// # Panics
/// Reject an unexpected receipt before the first round.
fn scheduled_period<'a>(
    source: &'a crate::SourceHandle,
    expected: &'a crate::SourceConfigurationSnapshot,
    controls: &'a crate::ControlSchedule,
    clock: &ControlledCadenceClock,
    window: Range<Instant>,
    interval: Duration,
) -> Result<Schedule<'a>, Failure> {
    let mut issuer: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    let mut driver: ControlledCadence<'a> =
        ControlledCadence::new(&mut issuer, clock, source, expected, controls)
            .map_err(|_| Failure::Control)?;
    let timing: CadenceTiming = CadenceTiming::new(clock, interval, window.start, window.end)
        .map_err(|_| Failure::Control)?;
    let update: CadenceUpdate = issuer
        .issue(clock, None, NonZeroU64::MIN, timing)
        .map_err(|_| Failure::Control)?;
    assert!(activate_schedule(&issuer, &mut driver, clock, &update, None)?.is_none());
    Ok((issuer, driver, update))
}

/// Activate the saved update. Transfer any displaced result once.
/// # Errors
/// Refuse failed policy transitions or a missing original outcome.
/// # Panics
/// Require the exact previous claim and frame, including after a lost acknowledgement.
fn activate_schedule(
    issuer: &CadencePolicyIssuer,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    update: &CadenceUpdate,
    prior: Option<&CadenceUpdate>,
) -> Result<Option<CadenceRoundReceipt>, Failure> {
    let saved: CadenceObservation = issuer
        .observe(update, CadenceEvidence::Saved)
        .map_err(|_| Failure::Control)?;
    driver
        .observe(&saved, clock)
        .map_err(|_| Failure::Control)?;
    let (status, previous): (CadenceStatus, Option<CadenceRoundReceipt>) = driver
        .activate(update, clock)
        .map_err(|_| Failure::Control)?
        .into_parts();
    assert!(!status.claimed);
    assert_eq!(
        driver
            .readback(update, clock)
            .map_err(|_| Failure::Control)?,
        status
    );
    assert_eq!(prior.is_some(), previous.is_some());
    if let Some(original) = prior {
        let receipt: &CadenceRoundReceipt = previous.as_ref().ok_or(Failure::Control)?;
        assert!(receipt.matches_claim(original.claim_identity()));
        assert!(!receipt.matches_claim(update.claim_identity()));
        assert!(receipt.matches_frame(&clock.frame_identity()));
    }
    Ok(previous)
}

/// Keep an already-due protected claim intact until the exact postponement
/// boundary. No producer call, permanent binding or worker may precede it.
/// # Errors
/// Preserve refusal to install or observe the intended schedule.
/// # Panics
/// Reject a debit, unexpected entry, changed timing or retained hold at expiry.
fn postpone_fit(
    fixture: &Fixture,
    issuer: &CadencePolicyIssuer,
    driver: &mut ControlledCadence<'_>,
    update: &CadenceUpdate,
    clock: &mut ControlledCadenceClock,
    release: Instant,
) -> Result<(), CadenceRefusal> {
    let original: CadenceStatus = driver.readback(update, clock)?;
    let request: CadenceDeferral = CadenceDeferral::PostponeUntil(release);
    let hold: CadenceHold = driver.defer(issuer, update, clock, request)?;
    let expected: CadenceStatus = CadenceStatus {
        deferral: Some(request),
        ..original
    };
    for _ in 0..2 {
        assert_eq!(driver.readback(update, clock)?, expected);
        assert_eq!(
            driver.trigger_series_for_test(clock, &fixture.installed.authority, |_, _, _| {
                std::panic::resume_unwind(Box::new("postponed claim entered acquisition"))
            }),
            CadenceTrigger::Deferred
        );
        assert!(matches!(
            fixture.installed.source.policy_snapshot(fixture.remote),
            Err(SourcePolicyError::UnknownEndpoint)
        ));
        assert!(driver.round_outcome().is_none());
    }
    clock.advance_to(release)?;
    assert_eq!(driver.readback(update, clock)?, original);
    assert_eq!(
        driver.resume(issuer, update, clock, &hold),
        Err(CadenceRefusal::Deferral)
    );
    Ok(())
}

/// Enter the same configured source and worker used by the series probe.
/// # Errors
/// Preserve an independent observation of every expected request.
/// # Panics
/// Reject a renewed cutoff, a second job or a claim without a complete fit.
#[test]
fn cadence_claims_one_authenticated_fit() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let policy: &LoopbackSource = &fixture.installed;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let now: Instant = Instant::now();
    let due: Instant = now
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let cutoff: Instant = now
        .checked_add(Duration::from_secs(15))
        .ok_or(Failure::Deadline)?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let (mut issuer, mut driver, original): Schedule<'_> = scheduled(
        &policy.source,
        &policy.expected,
        &controls,
        &clock,
        due..cutoff,
    )?;
    postpone_fit(&fixture, &issuer, &mut driver, &original, &mut clock, now)
        .map_err(|_| Failure::Control)?;
    let seen: [LoopbackPeerLeg<Instant>; 3] = scheduled_fit(
        &fixture,
        &mut driver,
        &clock,
        now..cutoff,
        (&SLOT, &ADMISSION),
        None,
    )?;
    assert_eq!(
        driver.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::AlreadyClaimed
    );
    let plain: crate::AddressRoundConfig =
        crate::AddressRoundConfig::new(&[fixture.remote], WAIT, WAIT)
            .map_err(|_| Failure::Control)?;
    assert_eq!(
        driver.trigger(&clock, plain),
        CadenceTrigger::AlreadyClaimed
    );
    let later: CadenceTiming =
        CadenceTiming::new(&clock, Duration::from_secs(180), now, fixture.mapping_end)
            .map_err(|_| Failure::Control)?;
    let next: CadenceUpdate = issuer
        .issue(
            &clock,
            Some(NonZeroU64::MIN),
            NonZeroU64::MIN.checked_add(1).ok_or(Failure::Control)?,
            later,
        )
        .map_err(|_| Failure::Control)?;
    assert_eq!(
        driver.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::Unreconciled
    );
    let receipt: CadenceRoundReceipt =
        activate_schedule(&issuer, &mut driver, &clock, &next, Some(&original))?
            .ok_or(Failure::Control)?;
    assert_eq!(
        (receipt.due(), receipt.claim_reading(), receipt.cutoff()),
        (due, now, cutoff)
    );
    assert!(driver.take_round_receipt().is_none());
    let CadenceRoundOutcome::ProtectedSeries(result) = receipt.into_outcome() else {
        return Err(Failure::Control);
    };
    let report: crate::ManagedProtectedSeriesReport = (*result).map_err(|_| Failure::Control)?;
    check_udp_series(&report, &seen, true, None)?;
    assert!(report.evidence().is_some());
    fixture
        .socket
        .set_nonblocking(true)
        .map_err(|_| Failure::Control)?;
    assert!(
        fixture
            .socket
            .recv_from(&mut [0; 1])
            .is_err_and(|error| error.kind() == std::io::ErrorKind::WouldBlock)
    );
    Ok(())
}

/// Observable changes at the real issuer, observer, worker or join edge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ChangeEdge {
    Requested,
    RequestUnmapped,
    RequestUnspent,
    RequestDenied,
    RequestClose,
    Period,
    PeriodAtCutoff,
    PeriodBeyondWait,
    PeriodForeign,
    PeriodPending,
    PeriodWithdrawn,
    PeriodResume,
    Saved,
    Future,
    IdleResume,
    LateWake,
    BeyondWait,
    Unmapped,
    Early,
    Expired,
    Pending,
    Foreign,
    Extended,
    Withdrawn,
    Resume,
    Adjustment,
    Abnormal,
    Close,
    Unwind,
}

/// Retain the initial save or the actual edit with an independently prescribed next due.
type OfferedChange = std::cell::OnceCell<(CadenceUpdate, Instant)>;

impl ChangeEdge {
    /// Only these cases explicitly request an earlier first measurement.
    fn requests(self) -> bool {
        matches!(
            self,
            Self::Requested
                | Self::RequestUnmapped
                | Self::RequestUnspent
                | Self::RequestDenied
                | Self::RequestClose
        )
    }

    /// Exercise the Windows entry's absent mapping with each start mode.
    fn unmapped(self) -> bool {
        matches!(self, Self::Unmapped | Self::RequestUnmapped)
    }

    /// Inject the failure only after the last worker actually retires.
    fn close_fails(self) -> bool {
        matches!(self, Self::Close | Self::Unwind | Self::RequestClose)
    }

    /// Use the original save and claim a new occurrence without a policy edit.
    fn keeps_period(self) -> bool {
        self.requests()
            || matches!(
                self,
                Self::Period
                    | Self::PeriodAtCutoff
                    | Self::PeriodBeyondWait
                    | Self::PeriodForeign
                    | Self::PeriodPending
                    | Self::PeriodWithdrawn
                    | Self::PeriodResume
            )
    }

    /// Polling never advances the fixture clock. Only these owners opt in.
    fn waits(self) -> bool {
        matches!(
            self,
            Self::Requested
                | Self::RequestUnmapped
                | Self::RequestClose
                | Self::Period
                | Self::PeriodResume
                | Self::Future
                | Self::IdleResume
                | Self::LateWake
                | Self::BeyondWait
        )
    }

    /// Start eight seconds behind on a three-second grid. Two missed ticks
    /// leave one second to the next, inside the independent peer timeout.
    /// For requests put the first grid point one second in the future.
    /// The longer controls isolate cutoff equality and the outer wait cap.
    /// # Errors
    /// Preserve an unrepresentable fixture anchor.
    fn anchor(self, start: Instant) -> Result<(Instant, Duration), Failure> {
        match self {
            Self::PeriodAtCutoff => Ok((start, Duration::from_secs(15))),
            Self::PeriodBeyondWait => Ok((start, Duration::from_secs(80))),
            _ if self.requests() => Ok((
                start
                    .checked_add(Duration::from_secs(1))
                    .ok_or(Failure::Deadline)?,
                Duration::from_secs(3),
            )),
            _ if self.keeps_period() => Ok((
                start
                    .checked_sub(Duration::from_secs(8))
                    .ok_or(Failure::Deadline)?,
                Duration::from_secs(3),
            )),
            _ => Ok((start, Duration::from_secs(120))),
        }
    }

    /// Keep the original cutoff and derive the separate successor limit.
    /// # Errors
    /// Preserve unrepresentable test coordinates.
    fn limits(self, start: Instant) -> Result<(Instant, Instant), Failure> {
        let span: u64 = if matches!(self, Self::BeyondWait | Self::PeriodBeyondWait) {
            90
        } else {
            15
        };
        let cutoff: Instant = start
            .checked_add(Duration::from_secs(span))
            .ok_or(Failure::Deadline)?;
        let limit: Instant = if self.keeps_period() {
            Some(cutoff)
        } else if self == Self::Extended {
            cutoff.checked_add(Duration::from_nanos(1))
        } else {
            cutoff.checked_sub(Duration::from_secs(3))
        }
        .ok_or(Failure::Deadline)?;
        Ok((cutoff, limit))
    }

    /// Observe installation before the wait. Inject a real idle notification
    /// or hold this owner beyond its unchanged cutoff without moving its clock.
    /// # Panics
    /// A missing installation, early claim or inaccessible observer fails the case.
    fn installed(
        self,
        status: CadenceStatus,
        update: &OfferedChange,
        target: &OnceLock<Arc<PowerTarget>>,
    ) -> bool {
        if !self.waits() {
            return false;
        }
        assert_eq!(
            status.installed,
            NonZeroU64::new(if self.keeps_period() { 1 } else { 2 })
        );
        assert!(!status.claimed);
        assert_eq!(
            status.due,
            update.get().map(|(_, due): &(CadenceUpdate, Instant)| *due)
        );
        assert!(status.due.is_some_and(|due: Instant| Instant::now() < due));
        if matches!(self, Self::IdleResume | Self::PeriodResume) {
            assert!(target.get().is_some_and(|power: &Arc<PowerTarget>| {
                power.deliver(PowerEvent::AutomaticResume).is_ok()
            }));
        } else if self == Self::LateWake {
            assert!(
                status
                    .cutoff
                    .is_some_and(|at: Instant| await_processing_floor(at).is_ok())
            );
        }
        true
    }

    /// Cases in which the second job must actually reach the peer.
    fn sends_again(self) -> bool {
        matches!(
            self,
            Self::Requested
                | Self::RequestUnmapped
                | Self::RequestClose
                | Self::Saved
                | Self::Period
                | Self::Future
                | Self::Unmapped
                | Self::Adjustment
                | Self::Close
                | Self::Abnormal
        )
    }

    /// Check the real submission edge against the original offer and apply
    /// the retirement fault only to the second authorized job.
    /// # Panics
    /// Fail on an extra, early, refused or overdue submission.
    fn hooks(self, index: usize, update: &OfferedChange, limit: Instant) -> Hooks {
        let mut hooks: Hooks = Hooks::none();
        if index != 0 {
            let now: Instant = Instant::now();
            assert!(index == 1 && self.sends_again(), "{self:?}");
            assert!(
                update
                    .get()
                    .is_some_and(|(_, due): &(CadenceUpdate, Instant)| *due <= now && now < limit)
            );
            if self == Self::Abnormal {
                hooks.before_retire = Some(Box::new(|| std::panic::resume_unwind(Box::new(()))));
            }
        }
        hooks
    }

    /// Issue a distinct lease for each job under the same clock, unless
    /// neither job has a qualified mapping.
    /// # Errors
    /// Return the first fixture or mapping refusal before registration.
    fn leases(
        self,
        fixture: &QuorumPeers,
        window: &Range<Instant>,
    ) -> Result<[Option<HistoryMappingLease>; 2], Failure> {
        let mut leases: [Option<HistoryMappingLease>; 2] = [None, None];
        if !self.unmapped() {
            let chart: Arc<HistoryClock> = history_clock()?;
            for lease in &mut leases {
                *lease = Some(super::history_worker::probe_lease(
                    &fixture.positions[0],
                    window.clone(),
                    &chart,
                )?);
            }
        }
        Ok(leases)
    }

    /// Supply a real issuer observation only after the worker has settled.
    /// # Errors
    /// Propagate the original schedule refusal. The unwind case never returns.
    fn offer<'a>(
        self,
        issuer: &mut CadencePolicyIssuer,
        clock: &mut ControlledCadenceClock,
        update: &'a OfferedChange,
        limit: Instant,
    ) -> Result<(&'a CadenceUpdate, CadenceObservation), CadenceRefusal> {
        if self == Self::Unwind {
            std::panic::resume_unwind(Box::new(self));
        }
        let now: Instant = Instant::now();
        clock.advance_to(now)?;
        let tick: Duration = Duration::from_nanos(1);
        let (due, cutoff): (Instant, Instant) = match self {
            Self::Future | Self::IdleResume | Self::LateWake => (
                now.checked_add(Duration::from_millis(100))
                    .ok_or(CadenceRefusal::Timing)?,
                limit,
            ),
            Self::BeyondWait => (
                limit.checked_sub(tick).ok_or(CadenceRefusal::Timing)?,
                limit,
            ),
            Self::Early => (now.checked_add(tick).ok_or(CadenceRefusal::Timing)?, limit),
            Self::Expired => (now.checked_sub(tick).ok_or(CadenceRefusal::Timing)?, now),
            _ => (now, limit),
        };
        let cutoff: Instant = if self == Self::LateWake {
            due.checked_add(tick).ok_or(CadenceRefusal::Timing)?
        } else {
            cutoff
        };
        let timing: CadenceTiming =
            CadenceTiming::new(clock, Duration::from_secs(180), due, cutoff)?;
        let mut foreign: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
        let (owner, prior): (&mut CadencePolicyIssuer, Option<NonZeroU64>) =
            if self == Self::Foreign {
                (&mut foreign, None)
            } else {
                (issuer, Some(NonZeroU64::MIN))
            };
        let revision: NonZeroU64 = NonZeroU64::MIN
            .checked_add(1)
            .ok_or(CadenceRefusal::RevisionOrder)?;
        update
            .set((owner.issue(clock, prior, revision, timing)?, due))
            .map_err(|_| CadenceRefusal::PendingUpdate)?;
        let (current, _): &(CadenceUpdate, Instant) =
            update.get().ok_or(CadenceRefusal::Observation)?;
        let evidence: CadenceEvidence = if self == Self::Pending {
            CadenceEvidence::CommitIndeterminate
        } else {
            CadenceEvidence::Saved
        };
        let observation: CadenceObservation = owner.observe(current, evidence)?;
        if self == Self::Withdrawn {
            clock.withdraw();
        }
        Ok((current, observation))
    }
}

/// Observe the actual gap with the source unlocked, a completed first fit
/// and a second issuer blocked on the same frame. Inject only boundary events.
/// # Errors
/// Preserve history custody failures, missing original delivery and clock refusals.
/// # Panics
/// Detect missing history, overlapping work or a retired provider.
fn confirm_join(
    edge: ChangeEdge,
    clock: &ControlledCadenceClock,
    other: &mut ControlledCadence<'_>,
    fixture: &QuorumPeers,
) -> Result<(), CadenceRefusal> {
    let expected: &crate::SourceConfigurationSnapshot = &fixture.positions[0];
    {
        let slot: MutexGuard<'_, SourceHistory> = fixture
            .owner
            .history_slot(expected)
            .map_err(|_| CadenceRefusal::Observation)?;
        assert!(slot.latest_attempt(expected, NonZeroU64::MIN));
        assert_eq!(slot.committed().is_none(), edge.unmapped());
    }
    assert_eq!(
        other.trigger_series_for_test(clock, &fixture.owner, refuse_unexpected),
        CadenceTrigger::RoundInFlight
    );
    Ok(())
}

/// Supply only the authorized continuation after observing the first join.
/// # Errors
/// Preserve the issuer, observation or deliberate callback refusal.
fn offer_change<'a>(
    edge: ChangeEdge,
    clock: &mut ControlledCadenceClock,
    (request, editor): (
        Option<CadenceRequest<'a>>,
        Option<&'a mut CadencePolicyIssuer>,
    ),
    target: &OnceLock<Arc<PowerTarget>>,
    update: &'a OfferedChange,
    limit: Instant,
) -> Result<CadenceSuccessor<'a>, CadenceRefusal> {
    if let Some((issuer, current)) = request {
        if edge == ChangeEdge::RequestDenied {
            return Err(CadenceRefusal::Observation);
        }
        return Ok(CadenceSuccessor::Period(issuer, current));
    }
    let issuer: &mut CadencePolicyIssuer = editor.ok_or(CadenceRefusal::Observation)?;
    if edge == ChangeEdge::Resume {
        target
            .get()
            .ok_or(CadenceRefusal::Observation)?
            .deliver(PowerEvent::AutomaticResume)
            .map_err(|_| CadenceRefusal::Observation)?;
    }
    if edge.keeps_period() {
        let (current, due): &(CadenceUpdate, Instant) =
            update.get().ok_or(CadenceRefusal::Observation)?;
        if edge == ChangeEdge::PeriodPending {
            let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(CadenceRefusal::RevisionOrder)?;
            let timing: CadenceTiming =
                CadenceTiming::new(clock, Duration::from_secs(17), *due, limit)?;
            let _pending: CadenceUpdate =
                issuer.issue(clock, Some(NonZeroU64::MIN), revision, timing)?;
        } else if edge == ChangeEdge::PeriodWithdrawn {
            clock.withdraw();
        }
        return Ok(CadenceSuccessor::Period(issuer, current));
    }
    let (current, saved): (&CadenceUpdate, CadenceObservation) =
        edge.offer(issuer, clock, update, limit)?;
    Ok(CadenceSuccessor::Saved(current, saved))
}

/// Exercise both real joins under the original callback and provider.
/// # Errors
/// Preserve local transport and mapping setup failure.
/// # Panics
/// Detect premature release, missing custody or a different unwind payload.
fn acquire_change(
    fixture: &QuorumPeers,
    (slot, admission): TurnOwners,
    (driver, issuer, other): (
        &mut ControlledCadence<'_>,
        &mut CadencePolicyIssuer,
        &mut ControlledCadence<'_>,
    ),
    clock: &mut ControlledCadenceClock,
    update: &OfferedChange,
    (window, limit): (Range<Instant>, Instant),
    edge: ChangeEdge,
) -> Result<Option<CadenceChange>, Failure> {
    use super::history_worker::{PassBoundary, pass_captures};
    use crate::nts_ke_experiment::job::SubmissionReservation;
    use crate::nts_ke_experiment::managed_preview::CatalogueInputs;
    use std::cell::Cell;

    let mut leases: [Option<HistoryMappingLease>; 2] = edge.leases(fixture, &window)?;
    let target: OnceLock<Arc<PowerTarget>> = OnceLock::new();
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let sent: Cell<usize> = Cell::new(0);
    let closed: Cell<bool> = Cell::new(false);
    let origin: u32 = super::next_capture_window();
    let boundary: PassBoundary = if edge == ChangeEdge::Adjustment {
        PassBoundary::AdjustmentStep
    } else {
        PassBoundary::Ordered
    };
    let mut prepare = |position: usize, _: &mut Config| -> Option<HistoryMappingLease> {
        assert_eq!(position, 0);
        leases.get_mut(sent.get()).and_then(Option::take)
    };
    let capture = |receiving: ManagedReceivingContext,
                   joined: &ReceivingOutcome|
     -> ManagedReceivingContext {
        assert_eq!(provider.get().map(Weak::strong_count), Some(1));
        pass_captures(receiving, joined, (origin, sent.get()), boundary)
    };
    let mut inputs: CatalogueInputs<'_> = CatalogueInputs::series(&mut prepare, &capture);
    let (request, editor): (Option<CadenceRequest<'_>>, Option<&mut CadencePolicyIssuer>) =
        if edge.requests() {
            let (current, _): &(CadenceUpdate, Instant) = update.get().ok_or(Failure::Control)?;
            (Some((issuer, current)), None)
        } else {
            (None, Some(issuer))
        };
    let result: std::thread::Result<CadenceChange> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            driver.acquire_change_for_test(
                (clock, request),
                &fixture.owner,
                |at: &mut ControlledCadenceClock| {
                    assert_eq!(sent.get(), 1);
                    assert!(!closed.get());
                    assert_eq!(provider.get().map(Weak::strong_count), Some(1));
                    confirm_join(edge, at, other, fixture)?;
                    offer_change(edge, at, (request, editor), &target, update, limit)
                },
                (
                    slot,
                    |power: Arc<PowerTarget>| {
                        assert!(target.set(power).is_ok());
                        Ok(|| {
                            assert!(!closed.replace(true));
                            assert_eq!(provider.get().map(Weak::strong_count), Some(0));
                            if edge.close_fails() {
                                Err(std::num::NonZeroU32::MIN)
                            } else {
                                Ok(())
                            }
                        })
                    },
                    |status: CadenceStatus| {
                        assert!(!closed.get() && sent.get() == 1);
                        assert_eq!(provider.get().map(Weak::strong_count), Some(1));
                        edge.installed(status, update, &target)
                    },
                ),
                |reservation: SubmissionReservation, requests: ProtectedRequests| {
                    assert!(!closed.get() && matches!(requests, ProtectedRequests::History));
                    let index: usize = sent.get();
                    let hooks: Hooks = edge.hooks(index, update, limit);
                    sent.set(index + 1);
                    super::submit_selected_loopback(
                        (reservation, requests),
                        admission,
                        Arc::clone(&provider),
                        if index == 0 { window.end } else { limit },
                        (fixture.peers[0].1, Some(fixture.wall)),
                        hooks,
                    )
                },
                &mut inputs,
            )
        }));
    assert!(closed.get(), "{edge:?}");
    match result {
        Ok(change) if edge != ChangeEdge::Unwind => Ok(Some(change)),
        Err(cause) if cause.downcast_ref::<ChangeEdge>() == Some(&ChangeEdge::Unwind) => Ok(None),
        _ => Err(Failure::Control),
    }
}

/// Verify the two independent authorities using the original peer observations
/// and current slot. A receipt alone cannot establish what reached Core.
/// # Errors
/// Preserve an absent report, mismatched terminal or missing history.
/// # Panics
/// Fail on lost history, an extra publication or incorrect close status.
fn verify_change(
    fixture: &QuorumPeers,
    edge: ChangeEdge,
    first: CadenceRoundReceipt,
    second: Option<CadenceRoundReceipt>,
    seen: &[PeerSeries],
) -> Result<(), Failure> {
    use crate::ManagedProtectedSeriesReport;
    use crate::nts_ke_experiment::RunFailed;
    let expected: &crate::SourceConfigurationSnapshot = &fixture.positions[0];
    let slot: MutexGuard<'_, SourceHistory> = fixture
        .owner
        .history_slot(expected)
        .map_err(Failure::SourcePolicy)?;
    assert!(slot.latest_attempt(expected, label(if seen.len() == 2 { 2 } else { 1 })?));
    let initial_reading: Instant = first.claim_reading();
    let anchor: Instant = first.due();
    let CadenceRoundOutcome::ProtectedSeries(original) = first.into_outcome() else {
        return Err(Failure::Control);
    };
    let original: ManagedProtectedSeriesReport = (*original).map_err(|_| Failure::Control)?;
    let close: Option<std::num::NonZeroU32> =
        edge.close_fails().then_some(std::num::NonZeroU32::MIN);
    check_udp_series(&original, &seen[0], false, close)?;
    if edge.requests() {
        let earliest: &ManagedProtectedReceipt = original.first().ok_or(Failure::Control)?;
        let opened: Instant = earliest.application_clock_captures()[0].monotonic();
        assert!(initial_reading <= opened && opened <= seen[0][0].received);
        assert!(seen[0][2].sending < anchor);
    }
    let replaced: bool = matches!(
        edge,
        ChangeEdge::Requested
            | ChangeEdge::RequestClose
            | ChangeEdge::Period
            | ChangeEdge::Saved
            | ChangeEdge::Future
            | ChangeEdge::Close
    );
    let mapped: bool = !edge.unmapped();
    assert_eq!(original.evidence().is_some(), mapped, "{edge:?}");
    assert_eq!(slot.committed().is_some(), mapped);
    assert_eq!(
        original.supplied_history(&slot),
        mapped && !replaced,
        "{edge:?}"
    );
    let Some(receipt) = second else {
        assert_eq!(seen.len(), 1);
        return Ok(());
    };
    let claimed: Instant = receipt.claim_reading();
    let CadenceRoundOutcome::ProtectedSeries(next) = receipt.into_outcome() else {
        return Err(Failure::Control);
    };
    if matches!(
        edge,
        ChangeEdge::Resume
            | ChangeEdge::IdleResume
            | ChangeEdge::PeriodResume
            | ChangeEdge::Abnormal
    ) {
        let refusal: SourceProtectedProbeFailure = (*next).err().ok_or(Failure::Control)?;
        if matches!(
            edge,
            ChangeEdge::Resume | ChangeEdge::IdleResume | ChangeEdge::PeriodResume
        ) {
            assert_eq!(seen.len(), 1);
            assert_eq!(
                refusal.idle_interruption(),
                Some(ManagedPowerObservation::Invalidated)
            );
        } else {
            assert_eq!(seen.len(), 2);
            assert!(claimed <= seen[1][0].received);
            assert!(matches!(refusal.run_failure(), RunFailed::Abnormal(_)));
        }
        return Ok(());
    }
    let report: ManagedProtectedSeriesReport = (*next).map_err(|_| Failure::Control)?;
    check_udp_series(&report, &seen[1], false, close)?;
    assert_eq!(report.supplied_history(&slot), replaced, "{edge:?}");
    let a: &ManagedProtectedReceipt = original.first().ok_or(Failure::Control)?;
    let b: &ManagedProtectedReceipt = report.first().ok_or(Failure::Control)?;
    assert!(!a.same_invocation(b) && !a.same_ke_association(b));
    let opening: Instant = b.application_clock_captures()[0].monotonic();
    assert!(claimed <= opening && opening <= seen[1][0].received);
    assert!(seen[0][2].sending <= seen[1][0].received);
    if replaced {
        let prior: MonotonicNs = original.evidence().ok_or(Failure::Control)?.admitted_at();
        assert!(prior <= report.evidence().ok_or(Failure::Control)?.inputs()[0].received_at());
    } else if mapped {
        assert_eq!(
            b.admission(),
            ProtectedReceiptAdmission::NativeAdjustmentChanged
        );
    } else {
        assert!(original.probe_complete() && report.probe_complete());
        assert_eq!(b.admission(), ProtectedReceiptAdmission::MappingUnavailable);
    }
    Ok(())
}

/// Match the new acknowledgement and claim separately. Reconciliation or
/// early admission cannot consume the old claim a second time.
/// # Errors
/// Reject missing or displaced activations and undelivered receipts.
/// # Panics
/// Detect a changed cutoff, lost claimant, unearned replay or false close.
fn change_receipts(
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    result: Option<CadenceChange>,
    update: Option<&(CadenceUpdate, Instant)>,
    limit: Instant,
    edge: ChangeEdge,
) -> Result<(CadenceRoundReceipt, Option<CadenceRoundReceipt>), Failure> {
    let prior: CadenceRoundReceipt = match result {
        Some(CadenceChange::Activated {
            activation,
            trigger,
        }) => {
            let (update, due): &(CadenceUpdate, Instant) = update.ok_or(Failure::Control)?;
            let expected: CadenceClaimIdentity = activation.claim_identity().clone();
            let (status, original): (CadenceStatus, Option<CadenceRoundReceipt>) =
                activation.into_parts();
            let revision: NonZeroU64 = label(if edge.keeps_period() { 1 } else { 2 })?;
            let seconds: u64 = if edge.keeps_period() { 3 } else { 180 };
            assert_eq!(
                (status.installed, status.saved),
                (Some(revision), Some(revision))
            );
            assert_eq!(status.interval, Some(Duration::from_secs(seconds)));
            assert_eq!(status.due, Some(*due));
            assert!(!status.claimed);
            let current: CadenceStatus = driver
                .readback(update, clock)
                .map_err(|_| Failure::Control)?;
            let unspent: bool = matches!(
                edge,
                ChangeEdge::RequestUnspent | ChangeEdge::Early | ChangeEdge::BeyondWait
            );
            assert_eq!(current.claimed, !unspent);
            let first: CadenceRoundReceipt = original.ok_or(Failure::Control)?;
            assert!(!first.matches_claim(&expected));
            assert_eq!(
                first.matches_claim(update.claim_identity()),
                edge.keeps_period()
            );
            if unspent {
                assert_eq!(trigger, CadenceTrigger::Early);
                assert!(driver.take_round_receipt().is_none());
                return Ok((first, None));
            }
            assert_eq!(trigger, CadenceTrigger::Claimed);
            let second: CadenceRoundReceipt =
                driver.take_round_receipt().ok_or(Failure::Control)?;
            assert!(
                second.matches_frame(&clock.frame_identity()) && second.matches_claim(&expected)
            );
            assert_eq!(
                second.matches_claim(update.claim_identity()),
                !edge.keeps_period()
            );
            assert_eq!(second.revision(), revision);
            if matches!(edge, ChangeEdge::Expired | ChangeEdge::LateWake) {
                assert_eq!(
                    Some(second.cutoff()),
                    due.checked_add(Duration::from_nanos(1))
                );
                if edge == ChangeEdge::Expired {
                    assert_eq!(second.claim_reading(), second.cutoff());
                } else {
                    assert!(second.claim_reading() >= second.cutoff());
                }
                assert!(matches!(
                    second.outcome(),
                    CadenceRoundOutcome::CutoffElapsed
                ));
                return Ok((first, None));
            }
            assert_eq!(status.due, Some(second.due()));
            if edge.waits() {
                assert!(second.due() <= second.claim_reading() && second.claim_reading() < limit);
            } else {
                assert_eq!(second.claim_reading(), second.due());
            }
            assert_eq!(second.cutoff(), limit);
            return Ok((first, Some(second)));
        }
        Some(CadenceChange::Refused(reason)) => {
            let refusal: CadenceRefusal = match edge {
                ChangeEdge::Foreign | ChangeEdge::PeriodForeign => CadenceRefusal::PolicyIssuer,
                ChangeEdge::Withdrawn | ChangeEdge::PeriodWithdrawn => CadenceRefusal::ClockFrame,
                ChangeEdge::Extended
                | ChangeEdge::PeriodAtCutoff
                | ChangeEdge::PeriodBeyondWait => CadenceRefusal::Timing,
                ChangeEdge::RequestDenied | ChangeEdge::Pending | ChangeEdge::PeriodPending => {
                    CadenceRefusal::Observation
                }
                _ => return Err(Failure::Control),
            };
            assert_eq!(reason, refusal);
            driver.take_round_receipt().ok_or(Failure::Control)?
        }
        None if edge == ChangeEdge::Unwind => {
            driver.take_round_receipt().ok_or(Failure::Control)?
        }
        _ => return Err(Failure::Control),
    };
    Ok((prior, None))
}

/// Retry the protected entry itself. A refused request cannot reach
/// acquisition, replace a result or move the scheduled instant.
/// # Panics
/// Any callback, unexpected trigger or changed readback fails the control.
fn refuse_request(
    driver: &mut ControlledCadence<'_>,
    clock: &mut ControlledCadenceClock,
    request: CadenceRequest<'_>,
    expected: CadenceTrigger,
) {
    let before: Result<CadenceStatus, CadenceRefusal> = driver.status(clock);
    let result: CadenceChange = driver.trigger_change_with(
        (clock, Some(request)),
        |_: &mut ControlledCadenceClock| Err(CadenceRefusal::Observation),
        (Duration::ZERO, |_: CadenceStatus| false),
        (),
        |(): &mut (),
         _: &crate::SourceConfigurationSnapshot,
         _: Instant,
         _: Option<&crate::ManagedProtectedSeriesReport>| {
            std::panic::resume_unwind(Box::new("unexpected requested work"))
        },
        |()| None,
    );
    assert!(matches!(result, CadenceChange::Original(actual) if actual == expected));
    assert_eq!(driver.status(clock), before);
}

/// Repeat the same explicit request before reading either receipt.
/// # Errors
/// Require the retained original update for every request case.
/// # Panics
/// The request cannot enter the provider again, even if a subsequent
/// occurrence of the same policy was installed and remains unspent.
fn replay_request(
    edge: ChangeEdge,
    fixture: &QuorumPeers,
    driver: &mut ControlledCadence<'_>,
    clock: &mut ControlledCadenceClock,
    issuer: &CadencePolicyIssuer,
    update: &OfferedChange,
) -> Result<(), Failure> {
    if edge.requests() {
        let (current, _): &(CadenceUpdate, Instant) = update.get().ok_or(Failure::Control)?;
        let expected: CadenceTrigger = match edge {
            ChangeEdge::RequestUnspent => CadenceTrigger::Unreconciled,
            ChangeEdge::RequestClose => CadenceTrigger::RoundInFlight,
            _ => CadenceTrigger::AlreadyClaimed,
        };
        if edge == ChangeEdge::RequestUnspent {
            refuse_refresh(
                fixture,
                driver,
                (clock, Some((issuer, current))),
                quorum_settings(2)?,
                renewal_settings(QuorumEdge::Complete)?,
                expected,
            );
        }
        for _ in 0..2 {
            refuse_request(driver, clock, (issuer, current), expected);
        }
    }
    Ok(())
}

/// With the same original installation and unspent worker, try a timer,
/// a foreign issuer, explicit holds and an unresolved edit before recovery.
/// # Errors
/// Preserve authority, pending edit and release failures.
/// # Panics
/// A new attempt or a changed claim before explicit release fails.
fn hold_request(
    driver: &mut ControlledCadence<'_>,
    clock: &mut ControlledCadenceClock,
    (issuer, current): (&mut CadencePolicyIssuer, &CadenceUpdate),
    foreign: &CadencePolicyIssuer,
    authority: &crate::SourcePolicyAuthority,
    anchor: Instant,
) -> Result<(), CadenceRefusal> {
    assert_eq!(
        driver.trigger_series_for_test(clock, authority, refuse_unexpected),
        CadenceTrigger::Early
    );
    refuse_request(
        driver,
        clock,
        (foreign, current),
        CadenceTrigger::Unreconciled,
    );
    for deferral in [
        CadenceDeferral::Pause,
        CadenceDeferral::PostponeUntil(anchor),
    ] {
        let hold: CadenceHold = driver.defer(issuer, current, clock, deferral)?;
        refuse_request(driver, clock, (issuer, current), CadenceTrigger::Deferred);
        driver.resume(issuer, current, clock, &hold)?;
    }
    let initial: CadenceStatus = driver.readback(current, clock)?;
    let timing: CadenceTiming = CadenceTiming::new(
        clock,
        Duration::from_secs(8),
        anchor,
        initial.cutoff.ok_or(CadenceRefusal::Timing)?,
    )?;
    let revision: NonZeroU64 = NonZeroU64::new(2).ok_or(CadenceRefusal::RevisionOrder)?;
    let draft: CadenceUpdate = issuer.issue(clock, initial.installed, revision, timing)?;
    refuse_request(
        driver,
        clock,
        (issuer, current),
        CadenceTrigger::Unreconciled,
    );
    driver.observe(
        &issuer.observe(&draft, CadenceEvidence::NotCommitted)?,
        clock,
    )?;
    refuse_request(
        driver,
        clock,
        (issuer, &draft),
        CadenceTrigger::Unreconciled,
    );
    assert_eq!(driver.readback(current, clock)?, initial);
    assert!(!initial.claimed && driver.round_outcome().is_none());
    Ok(())
}

/// Use one source and one genuine peer. No fixture directly grants a claim,
/// installs history, or makes a second managed provider.
/// # Errors
/// Preserve fixture, socket, scheduler and readback errors.
/// # Panics
/// Reject missing packets, apparent retirement or changed accounting.
fn run_change(owners: TurnOwners, edge: ChangeEdge) -> Result<(), Failure> {
    let fixture: QuorumPeers = QuorumPeers::new()?;
    let source: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let start: Instant = Instant::now();
    let (cutoff, limit): (Instant, Instant) = edge.limits(start)?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, start);
    let first: &crate::SourceConfigurationSnapshot = &fixture.positions[0];
    let (anchor, interval): (Instant, Duration) = edge.anchor(start)?;
    let (mut issuer, mut driver, original): Schedule<'_> =
        scheduled_period(&source, first, &controls, &clock, anchor..cutoff, interval)?;
    let (mut foreign, mut other, _): Schedule<'_> =
        scheduled(&source, first, &controls, &clock, start..cutoff)?;
    let update: OfferedChange = OfferedChange::new();
    let identity: CadenceClaimIdentity = original.claim_identity().clone();
    if edge == ChangeEdge::Requested {
        hold_request(
            &mut driver,
            &mut clock,
            (&mut issuer, &original),
            &foreign,
            &fixture.owner,
            anchor,
        )
        .map_err(|_| Failure::Control)?;
        assert!(matches!(
            source.policy_snapshot(fixture.peers[0].1),
            Err(SourcePolicyError::UnknownEndpoint)
        ));
    }
    if edge.keeps_period() {
        let until: Duration = if anchor == start {
            interval
        } else {
            Duration::from_secs(1)
        };
        let due: Instant = start.checked_add(until).ok_or(Failure::Deadline)?;
        update.set((original, due)).map_err(|_| Failure::Control)?;
    }
    let editor: &mut CadencePolicyIssuer = if edge == ChangeEdge::PeriodForeign {
        &mut foreign
    } else {
        &mut issuer
    };
    let both: bool = edge.sends_again();
    let socket: &UdpSocket = &fixture.peers[0].0;
    let (result, seen): (Option<CadenceChange>, Vec<PeerSeries>) = std::thread::scope(|scope| {
        let peer: std::thread::ScopedJoinHandle<'_, Result<Vec<PeerSeries>, Failure>> =
            std::thread::Builder::new()
                .spawn_scoped(scope, || -> Result<Vec<PeerSeries>, Failure> {
                    let mut packets: Vec<PeerSeries> = Vec::with_capacity(2);
                    packets.push(serve_agreeing(socket, true)?);
                    if both {
                        packets.push(serve_agreeing(socket, true)?);
                    }
                    Ok(packets)
                })
                .map_err(|_| Failure::Control)?;
        let result: Option<CadenceChange> = acquire_change(
            &fixture,
            owners,
            (&mut driver, editor, &mut other),
            &mut clock,
            &update,
            (start..cutoff, limit),
            edge,
        )?;
        if edge == ChangeEdge::Future {
            let Some(CadenceChange::Activated { trigger, .. }) = result.as_ref() else {
                return Err(Failure::Control);
            };
            assert_eq!(*trigger, CadenceTrigger::Claimed, "saved future revision");
        }
        Ok::<_, Failure>((result, peer.join().map_err(|_| Failure::Control)??))
    })?;
    replay_request(edge, &fixture, &mut driver, &mut clock, &issuer, &update)?;
    fixture.quiet()?;
    let (prior, next): (CadenceRoundReceipt, Option<CadenceRoundReceipt>) =
        change_receipts(&mut driver, &clock, result, update.get(), limit, edge)?;
    assert!(prior.matches_claim(&identity) && prior.matches_frame(&clock.frame_identity()));
    assert_eq!(prior.due(), anchor);
    assert_eq!(
        (prior.revision(), prior.claim_reading(), prior.cutoff()),
        (NonZeroU64::MIN, start, cutoff)
    );
    assert!(driver.take_round_receipt().is_none());
    let snapshot: SourcePolicySnapshot = source
        .policy_snapshot(fixture.peers[0].1)
        .map_err(Failure::SourcePolicy)?;
    let debit: u64 = if both { 7 } else { 4 };
    assert_eq!(
        (snapshot.source().revision(), snapshot.endpoint().revision()),
        (debit, debit)
    );
    check_replay(edge, &mut driver, &mut other, &clock, &fixture.owner);
    verify_change(&fixture, edge, prior, next, &seen)
}

/// Check both drivers after the joined attempt and observer close.
/// # Panics
/// A spent claim cannot run again. Uncertain retirement fences both drivers.
fn check_replay(
    edge: ChangeEdge,
    driver: &mut ControlledCadence<'_>,
    other: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    authority: &crate::SourcePolicyAuthority,
) {
    let held: bool = edge.close_fails() || edge == ChangeEdge::Abnormal;
    let replay: CadenceTrigger = match edge {
        ChangeEdge::Pending | ChangeEdge::Extended | ChangeEdge::PeriodPending => {
            CadenceTrigger::Unreconciled
        }
        ChangeEdge::Withdrawn | ChangeEdge::PeriodWithdrawn => CadenceTrigger::FrameUnavailable,
        ChangeEdge::RequestUnspent | ChangeEdge::Early | ChangeEdge::BeyondWait => {
            CadenceTrigger::Early
        }
        _ if held => CadenceTrigger::RoundInFlight,
        _ => CadenceTrigger::AlreadyClaimed,
    };
    assert_eq!(
        driver.trigger_series_for_test(clock, authority, refuse_unexpected),
        replay
    );
    let contender: CadenceTrigger = if held {
        CadenceTrigger::RoundInFlight
    } else if matches!(edge, ChangeEdge::Withdrawn | ChangeEdge::PeriodWithdrawn) {
        CadenceTrigger::FrameUnavailable
    } else {
        CadenceTrigger::Claimed
    };
    assert_eq!(
        other.trigger_series_for_test(clock, authority, refuse_unexpected),
        contender
    );
}

/// Compare fixed millisecond examples on both sides of an exact tick.
/// No wall-clock sampling or sleep participates in the expected result.
/// # Errors
/// Preserve unrepresentable fixture coordinates or a refused valid grid.
/// # Panics
/// Reject catch-up, drift, an unbounded wait or admission at the cutoff.
fn check_period_edges() -> Result<(), Failure> {
    let anchor: Instant = Instant::now();
    let at = |milliseconds: u64| -> Result<Instant, Failure> {
        anchor
            .checked_add(Duration::from_millis(milliseconds))
            .ok_or(Failure::Deadline)
    };
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, anchor);
    let interval: Duration = Duration::from_millis(10);
    let timing: CadenceTiming =
        CadenceTiming::new(&clock, interval, anchor, at(50)?).map_err(|_| Failure::Control)?;
    let early: Instant = anchor.checked_sub(interval).ok_or(Failure::Deadline)?;
    assert_eq!(timing.following_due(early, interval), Ok(anchor));
    assert_eq!(
        timing.following_due(early, Duration::from_millis(9)),
        Err(CadenceRefusal::Timing)
    );
    for (elapsed, due) in [(0, 10), (29, 30), (30, 40), (31, 40)] {
        assert_eq!(timing.following_due(at(elapsed)?, interval), Ok(at(due)?));
    }
    assert_eq!(
        timing.following_due(at(30)?, Duration::from_millis(9)),
        Err(CadenceRefusal::Timing)
    );
    assert_eq!(
        timing.following_due(at(40)?, interval),
        Err(CadenceRefusal::Timing)
    );
    Ok(())
}

/// Use the original period or the saved successor and compare the unmapped caller.
/// # Errors
/// Preserve the first fixture or acquisition failure.
#[test]
fn cadence_installs_second_protected_revision() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 10] = [const { WorkerSlot::new() }; 10];
    static CLAIMS: [ProcessAdmission; 10] = [const { ProcessAdmission::new() }; 10];
    check_period_edges()?;
    let edges: [ChangeEdge; 10] = [
        ChangeEdge::Saved,
        ChangeEdge::Future,
        ChangeEdge::BeyondWait,
        ChangeEdge::LateWake,
        ChangeEdge::Unmapped,
        ChangeEdge::Early,
        ChangeEdge::Expired,
        ChangeEdge::Period,
        ChangeEdge::Requested,
        ChangeEdge::RequestUnmapped,
    ];
    for (owners, edge) in SLOTS.iter().zip(&CLAIMS).zip(edges) {
        run_change(owners, edge)?;
    }
    Ok(())
}

/// Keep mismatched, overlong and unsettled changes away from the worker.
/// # Errors
/// Preserve the first fixture or acquisition failure.
#[test]
fn cadence_refuses_unauthorized_second_revision() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 11] = [const { WorkerSlot::new() }; 11];
    static CLAIMS: [ProcessAdmission; 11] = [const { ProcessAdmission::new() }; 11];
    let edges: [ChangeEdge; 11] = [
        ChangeEdge::Pending,
        ChangeEdge::Foreign,
        ChangeEdge::Extended,
        ChangeEdge::Withdrawn,
        ChangeEdge::PeriodAtCutoff,
        ChangeEdge::PeriodBeyondWait,
        ChangeEdge::PeriodForeign,
        ChangeEdge::PeriodPending,
        ChangeEdge::PeriodWithdrawn,
        ChangeEdge::RequestDenied,
        ChangeEdge::RequestUnspent,
    ];
    for (owners, edge) in SLOTS.iter().zip(&CLAIMS).zip(edges) {
        run_change(owners, edge)?;
    }
    Ok(())
}

/// Retain the original fit after idle power, a reversed context or join loss.
/// # Errors
/// Preserve the first fixture or acquisition failure.
#[test]
fn cadence_keeps_first_on_interrupted_change() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 5] = [const { WorkerSlot::new() }; 5];
    static CLAIMS: [ProcessAdmission; 5] = [const { ProcessAdmission::new() }; 5];
    let edges: [ChangeEdge; 5] = [
        ChangeEdge::Resume,
        ChangeEdge::IdleResume,
        ChangeEdge::Adjustment,
        ChangeEdge::Abnormal,
        ChangeEdge::PeriodResume,
    ];
    for (owners, edge) in SLOTS.iter().zip(&CLAIMS).zip(edges) {
        run_change(owners, edge)?;
    }
    Ok(())
}

/// Keep the original frame fenced if the shared observer failed to retire.
/// # Errors
/// Preserve the first fixture or acquisition failure.
#[test]
fn cadence_holds_frame_across_shared_observer() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let edges: [ChangeEdge; 3] = [
        ChangeEdge::Close,
        ChangeEdge::Unwind,
        ChangeEdge::RequestClose,
    ];
    for (owners, edge) in SLOTS.iter().zip(&CLAIMS).zip(edges) {
        run_change(owners, edge)?;
    }
    Ok(())
}

/// Two distinct loopback sockets, KE endpoints, source revisions and operator labels.
struct QuorumPeers {
    peers: [(UdpSocket, SocketAddr); 2],
    owner: crate::SourcePolicyAuthority,
    positions: [crate::SourceConfigurationSnapshot; 2],
    /// The declared fixed-date software clock for both clients' observations.
    wall: std::time::SystemTime,
}

/// Checked contributor policy and absolute cap for one ordered renewal.
type Renewal = (
    time_core::FixtureConditionedCombinationParameters,
    time_core::FixtureRootDistanceLimit,
);

/// Exercise the same acquisition owner with one changed edge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum QuorumEdge {
    /// Every selected worker retires normally.
    Complete,
    /// Refuse the last submission with no corresponding packet.
    Submission,
    /// The last worker faults after recording its operation.
    Abnormal,
    /// All workers finish but the common observer fails to close.
    Close,
    /// Invalid selection must stop before worker acquisition.
    Preflight,
    /// The Windows caller has no qualified lease.
    Unmapped,
    /// Tighten only the absolute distance ceiling.
    Distance,
    /// Return the original cutoff at the final comparison close.
    Cutoff,
}

/// One permanent worker slot and its provider admission for a complete turn.
type TurnOwners = (&'static WorkerSlot, &'static ProcessAdmission);
/// Actual peer observations for each attempted series.
type PeerSeries = [LoopbackPeerLeg<Instant>; 3];

/// Prepare exactly the passes and mapping count declared by the selected trigger.
/// The actual comparison settings come from the caller's request.
fn quorum_plan(
    (horizon, quorum, renewal): (MonotonicDurationNs, ConfiguredQuorum, Option<Renewal>),
) -> (CatalogueComparison, CataloguePasses, usize) {
    match renewal {
        Some((rules, limit)) => (
            CatalogueComparison::combination(horizon, quorum, rules, limit),
            CataloguePasses::Refresh,
            4,
        ),
        None => (
            CatalogueComparison {
                quorum,
                horizon,
                choice: None,
            },
            CataloguePasses::One,
            2,
        ),
    }
}

impl QuorumPeers {
    /// Install both declared positions in one real policy, with no shared endpoint.
    /// # Errors
    /// Preserve socket, peer declaration and policy errors.
    fn new() -> Result<Self, Failure> {
        Self::with_policy(super::history_worker::catalogue(2)?)
    }

    /// Exercise the same two installed definitions under explicit slot limits.
    /// # Errors
    /// Preserve socket, revision and declaration refusals.
    fn with_policy(mut owner: crate::SourcePolicyAuthority) -> Result<Self, Failure> {
        use super::history_worker::{SeriesTrial, series_vector};
        use crate::{KePreviewTarget, SourceAddressSet};
        use time_core::DeclaredOperator;

        let wall: std::time::SystemTime = series_vector(SeriesTrial::Aligned)?
            .1
            .ok_or(Failure::Control)?;
        let peers: [(UdpSocket, SocketAddr); 2] =
            [bind_managed_loopback_peer()?, bind_managed_loopback_peer()?];
        let mut install = |index: u16| -> Result<crate::SourceConfigurationSnapshot, Failure> {
            let peer: SocketAddr = peers.get(usize::from(index)).ok_or(Failure::Endpoint)?.1;
            let source: crate::SourceHandle = owner
                .source(usize::from(index))
                .map_err(Failure::SourcePolicy)?;
            let label: NonZeroU64 =
                NonZeroU64::new(44 + u64::from(index)).ok_or(Failure::Control)?;
            let target: KePreviewTarget = KePreviewTarget::for_catalogue(
                SocketAddr::new(
                    peer.ip(),
                    4460_u16.checked_add(index).ok_or(Failure::Endpoint)?,
                ),
                "Time.Example",
                Some(DeclaredOperator::new(label)),
            )
            .map_err(|_| Failure::Arguments)?;
            let addresses: SourceAddressSet =
                SourceAddressSet::new(&[peer]).map_err(Failure::SourcePolicy)?;
            let original: crate::SourceConfigurationSnapshot = owner
                .install_ke_preview_configuration(&source, addresses, target)
                .map_err(Failure::SourcePolicy)?;
            owner
                .replace_source_scale(&original, SourceScale::UnsmearedUtc)
                .map_err(Failure::SourcePolicy)
        };
        let positions: [crate::SourceConfigurationSnapshot; 2] = [install(0)?, install(1)?];
        Ok(Self {
            peers,
            owner,
            positions,
            wall,
        })
    }

    /// Inject controlled KE, native capture and clock declarations at the existing
    /// catalogue edges. Leave ordering, owner, transport, publication and close intact.
    /// # Errors
    /// Preserve setup or original worker failure.
    /// # Panics
    /// Require one observer, no acquisition on invalid membership and the original deadline.
    fn acquire(
        &self,
        authority: &crate::SourcePolicyAuthority,
        expected: &[crate::SourceConfigurationSnapshot],
        window: Range<Instant>,
        settings: (MonotonicDurationNs, ConfiguredQuorum, Option<Renewal>),
        (slot, admission): TurnOwners,
        edge: QuorumEdge,
    ) -> Result<crate::ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure> {
        use super::history_worker::{PassBoundary, pass_captures, probe_lease};
        use super::pair_preparation_refusal as refused;
        use crate::nts_ke_experiment::job::{SubmissionReservation, SubmitError};
        use crate::nts_ke_experiment::managed_preview::{CatalogueInputs, CatalogueRead};
        use std::cell::Cell;

        let installed: &crate::SourcePolicyAuthority = &self.owner;
        assert!(std::ptr::eq(authority, installed));
        let clock: Arc<HistoryClock> = history_clock().map_err(refused)?;
        let (request, passes, jobs): (CatalogueComparison, CataloguePasses, usize) =
            quorum_plan(settings);
        let mut leases: [Option<HistoryMappingLease>; 4] = [const { None }; 4];
        if edge != QuorumEdge::Unmapped {
            for (lease, source) in leases
                .iter_mut()
                .take(jobs)
                .zip(self.positions.iter().cycle())
            {
                *lease = Some(probe_lease(source, window.clone(), &clock).map_err(refused)?);
            }
        }
        let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
        let sent: Cell<usize> = Cell::new(0);
        let closed: Cell<bool> = Cell::new(false);
        let origin: u32 = super::next_capture_window();
        let mut deadline_read: bool = false;
        let mut inputs: CatalogueInputs<'_> = CatalogueInputs {
            prepare: &mut |index: usize, _: &mut Config| {
                assert_eq!(index, sent.get() % self.positions.len());
                leases.get_mut(sent.get()).and_then(Option::take)
            },
            capture: &|context, joined| {
                assert_eq!(provider.get().map(Weak::strong_count), Some(1));
                pass_captures(context, joined, (origin, sent.get()), PassBoundary::Ordered)
            },
            read: Some(&mut |at: CatalogueRead| {
                if edge == QuorumEdge::Cutoff && at == CatalogueRead::Closing && sent.get() == 4 {
                    assert!(!deadline_read);
                    deadline_read = true;
                    return window.end;
                }
                Instant::now()
            }),
            before_close: None,
            after_reference: None,
            transpose_absence: None,
            continuation: None,
        };
        let outcome: Result<
            crate::ManagedProtectedCataloguePairReport,
            SourceProtectedProbeFailure,
        > = authority.invoke_catalogue_for_test(
            (expected, window.end, Some(request), passes),
            || {
                assert_ne!(edge, QuorumEdge::Preflight);
                ManagedWorker::new(slot)
            },
            |_: Arc<PowerTarget>| {
                Ok(|| {
                    assert!(!closed.replace(true));
                    if edge == QuorumEdge::Close {
                        Err(std::num::NonZeroU32::MIN)
                    } else {
                        Ok(())
                    }
                })
            },
            |reservation: SubmissionReservation, requests: ProtectedRequests| {
                assert!(!closed.get() && matches!(requests, ProtectedRequests::History));
                let index: usize = sent.get();
                assert!(index < jobs);
                let last: bool = index + 1 == jobs;
                let remote: SocketAddr = self.peers[index % self.peers.len()].1;
                if last && edge == QuorumEdge::Submission {
                    return Err(SubmitError::Control);
                }
                let mut hooks: Hooks = Hooks::none();
                if last && edge == QuorumEdge::Abnormal {
                    hooks.before_retire =
                        Some(Box::new(|| std::panic::resume_unwind(Box::new(()))));
                }
                sent.set(index + 1);
                super::submit_selected_loopback(
                    (reservation, requests),
                    admission,
                    Arc::clone(&provider),
                    window.end,
                    (remote, Some(self.wall)),
                    hooks,
                )
            },
            &mut inputs,
        );
        assert_eq!(closed.get(), edge != QuorumEdge::Preflight);
        assert_eq!(deadline_read, edge == QuorumEdge::Cutoff);
        outcome
    }

    /// Require zero committed history, recorded attempts and transmitted packets.
    /// # Errors
    /// Preserve policy and socket failures.
    /// # Panics
    /// Detect a protected effect on either original position.
    fn unused(&self) -> Result<(), Failure> {
        for position in &self.positions {
            let history: MutexGuard<'_, SourceHistory> = self
                .owner
                .history_slot(position)
                .map_err(Failure::SourcePolicy)?;
            assert!(!history.latest_attempt(position, NonZeroU64::MIN));
            assert!(history.committed().is_none());
        }
        self.quiet()
    }

    /// After joining the worker and peer, neither socket may hold another request.
    /// # Errors
    /// Preserve socket control failure.
    /// # Panics
    /// A packet, closed socket or unrelated error contradicts a clean stop.
    fn quiet(&self) -> Result<(), Failure> {
        for (socket, _) in &self.peers {
            socket.set_nonblocking(true).map_err(|_| Failure::Control)?;
            assert!(
                socket
                    .recv_from(&mut [0; 1])
                    .is_err_and(|error| { error.kind() == std::io::ErrorKind::WouldBlock })
            );
        }
        Ok(())
    }
}

/// Keep the two-second projection horizon independent of the acquisition deadline.
/// # Errors
/// Propagate unrepresentable timing or quorum inputs.
fn quorum_settings(minimum: u8) -> Result<(MonotonicDurationNs, ConfiguredQuorum), Failure> {
    let horizon: MonotonicDurationNs = MonotonicNs::new(2_000_000_000)
        .duration_since(MonotonicNs::new(0))
        .map_err(|_| Failure::Deadline)?;
    Ok((
        horizon,
        ConfiguredQuorum::new(minimum).map_err(|_| Failure::Control)?,
    ))
}

/// Compare original datagram observations, ordered series, exact committed
/// triplets and the immutable request after replacement of the schedule.
/// # Errors
/// Propagate collection, policy and missing report errors.
/// # Panics
/// Detect a lost position, invented vote, crossed publication or false release.
fn check_quorum_pass(
    fixture: &QuorumPeers,
    report: &crate::ManagedProtectedCatalogueReport,
    seen: &[PeerSeries],
    quorum: ConfiguredQuorum,
    edge: QuorumEdge,
) -> Result<(), Failure> {
    use crate::ProtectedAgreementKind::{AvailabilityUnknown, InsufficientGroups, Witnessed};
    use crate::nts_ke_experiment::RunFailed;

    assert_eq!(report.population(), 2);
    let short: bool = matches!(edge, QuorumEdge::Abnormal | QuorumEdge::Submission);
    assert_eq!(report.series().len(), if short { 1 } else { 2 });
    assert_eq!(
        seen.len(),
        if edge == QuorumEdge::Submission { 1 } else { 2 }
    );
    assert_eq!(
        report.power_unregistration_error(),
        (edge == QuorumEdge::Close).then_some(std::num::NonZeroU32::MIN)
    );
    let interrupted: Option<&RunFailed> = report
        .interruption()
        .map(SourceProtectedProbeFailure::run_failure);
    assert!(matches!(
        (edge, interrupted),
        (QuorumEdge::Abnormal, Some(RunFailed::Abnormal(_)))
            | (QuorumEdge::Submission, Some(RunFailed::Submission(_)))
            | (QuorumEdge::Complete | QuorumEdge::Close, None)
    ));
    let wall: std::time::SystemTime = std::time::UNIX_EPOCH
        .checked_add(Duration::from_secs(2_802_929_246))
        .ok_or(Failure::Deadline)?;
    for (index, position) in fixture.positions.iter().enumerate() {
        let slot: MutexGuard<'_, SourceHistory> = fixture
            .owner
            .history_slot(position)
            .map_err(Failure::SourcePolicy)?;
        if let Some(series) = report.series().get(index) {
            assert!(series.configuration().same_configuration(position));
            check_udp_series(
                series,
                seen.get(index).ok_or(Failure::Control)?,
                false,
                None,
            )?;
            assert!(series.supplied_history(&slot));
            let ManagedProtectedTerminal::Ordinary(last) = series.terminal() else {
                return Err(Failure::Control);
            };
            for packet in [series.first(), series.middle(), Some(last)] {
                let captures: [SoftwareClock; 3] =
                    packet.ok_or(Failure::Control)?.application_clock_captures();
                assert!(
                    captures
                        .iter()
                        .all(|sample: &SoftwareClock| sample.utc() == wall)
                );
            }
        } else {
            assert!(slot.committed().is_none());
        }
    }
    if short {
        assert_eq!(report.quorum_status(), Some((quorum, AvailabilityUnknown)));
        assert!(matches!(report.operator_decision(), Some(Err(_))));
    } else if quorum.value() == 3 {
        assert_eq!(report.quorum_status(), Some((quorum, InsufficientGroups)));
    } else {
        assert_eq!(
            report.quorum_status(),
            Some((quorum, Witnessed)),
            "original refusal: {:?}",
            report.operator_decision().and_then(Result::err)
        );
        let comparison: crate::ProtectedHistoryComparison = report
            .operator_decision()
            .ok_or(Failure::Control)?
            .map_err(|_| Failure::Control)?
            .comparison();
        assert!(comparison.by_declared_operator() && comparison.has_common_tick());
        assert_eq!(comparison.maximum_depth(), 2);
        assert_eq!(comparison.threshold().working(), 2);
        assert_eq!(comparison.threshold().required(), 2);
    }
    fixture.quiet()
}

/// The peer moves both timestamps of the middle observation by 1/1024 s.
/// This yields residuals for the inverse-variance weights without changing
/// the server processing interval or manufacturing a variance in Core.
/// # Errors
/// Refuse unsupported checked fixture settings before admission.
fn renewal_settings(edge: QuorumEdge) -> Result<Renewal, Failure> {
    let rank: time_core::FixturePrincipalParameters =
        time_core::FixturePrincipalParameters::new(1.0, 1.0).map_err(|_| Failure::Arguments)?;
    let combine: time_core::FixtureCombinationParameters =
        time_core::FixtureCombinationParameters::new(2.0, 0.0).map_err(|_| Failure::Arguments)?;
    let rules: time_core::FixtureConditionedCombinationParameters =
        time_core::FixtureConditionedCombinationParameters::new(rank, combine, 1.0)
            .map_err(|_| Failure::Arguments)?
            .with_operator_support(time_core::FixtureOperatorFaultBudget::NoFaults);
    // The sealed T2/T3 pair spans 0x11111111 seconds. This large ceiling
    // belongs only to those packet fixtures, never to an operational peer.
    let seconds: f64 = if edge == QuorumEdge::Distance {
        1.0
    } else {
        150_000_000.0
    };
    Ok((
        rules,
        time_core::FixtureRootDistanceLimit::new(seconds).map_err(|_| Failure::Arguments)?,
    ))
}

/// Check the initial selection or a single original replacement. Only a
/// renewal of the principal can consume new credit on this stable pair.
/// # Errors
/// Reject missing principal, report or conditional support.
/// # Panics
/// Catch a fresh estimate from a retained position or a changed electorate.
fn check_earned_estimate(
    observed: &crate::ProtectedOperatorObservation,
    replaced: Option<usize>,
    leader: usize,
    cutoff: Instant,
) -> Result<(), Failure> {
    use time_core::FixtureCombinationSourceStatus::{Contributor, Principal};
    use time_core::FixturePrincipalOutcomeKind::{ReferenceReady, RetainedWithoutNewEstimate};
    let update: &time_core::FixtureReferenceUpdate =
        observed.reference_update().ok_or(Failure::Control)?;
    let earns: bool = replaced.is_none_or(|i: usize| i == leader);
    assert_eq!(update.updated_position(), replaced);
    assert_eq!(update.principal_position(), Some(leader));
    assert_eq!(
        update.kind(),
        if earns {
            ReferenceReady
        } else {
            RetainedWithoutNewEstimate
        }
    );
    assert_eq!(update.estimate().is_some(), earns);
    assert!(observed.principal_requested() && observed.combination_requested());
    assert!(observed.projection_coordinate() <= observed.closing_coordinate());
    assert!(observed.closing_coordinate() <= observed.earliest_input_cutoff());
    assert!(observed.projected_at() <= observed.checked_at() && observed.checked_at() < cutoff);
    let comparison: crate::ProtectedHistoryComparison = observed.comparison();
    assert!(comparison.by_declared_operator() && comparison.has_common_tick());
    assert_eq!(
        (
            comparison.threshold().working(),
            comparison.threshold().required(),
            comparison.maximum_depth()
        ),
        (2, 2, 2)
    );
    if let Some(estimate) = update.estimate() {
        assert_eq!(estimate.principal_position(), leader);
        assert_eq!(
            estimate.statuses(),
            [0, 1].map(|i: usize| if i == leader { Principal } else { Contributor })
        );
        let support: time_core::FixtureOperatorSupport =
            estimate.operator_support().ok_or(Failure::Control)?;
        assert_eq!(support.working(), 2);
        assert!(support.bounds_q33().is_some() && estimate.maximum_displacement_q33().is_some());
        assert!(
            estimate.phase_seconds().is_finite()
                && estimate.rate_standard_deviation_seconds_per_second() > 0.0
        );
    }
    Ok(())
}

/// Check the actual peer order, retained slot identities and the population
/// seen after replacing just A. B must still come from the original pass.
/// # Errors
/// Reject a missing receipt, phase estimate, slot, or comparison.
/// # Panics
/// Detect extra work, lost earlier decisions, or credit after refusal.
fn check_refresh(
    fixture: &QuorumPeers,
    pair: &crate::ManagedProtectedCataloguePairReport,
    seen: &[PeerSeries],
    quorum: ConfiguredQuorum,
    edge: QuorumEdge,
    cutoff: Instant,
) -> Result<(), Failure> {
    use crate::ProtectedHistoryError::{Core, MappingUnavailable};
    use time_core::FixtureConditionedError::{ExcessDistance, Quorum};
    let first: &crate::ManagedProtectedCatalogueReport = pair.first();
    let refusal: Option<crate::ProtectedHistoryError> = match edge {
        QuorumEdge::Unmapped => Some(MappingUnavailable),
        QuorumEdge::Distance => Some(Core(ExcessDistance)),
        _ if quorum.value() == 3 => Some(Core(Quorum(
            time_core::QuorumError::InsufficientWorkingGroups,
        ))),
        _ => None,
    };
    let close: Option<std::num::NonZeroU32> =
        (edge == QuorumEdge::Close).then_some(std::num::NonZeroU32::MIN);
    let jobs: usize = if refusal.is_some() {
        2
    } else if edge == QuorumEdge::Submission {
        3
    } else {
        4
    };
    assert_eq!(first.series().len(), 2);
    assert!(first.interruption().is_none());
    assert_eq!(seen.len(), jobs);
    for (index, (_, peer)) in fixture.peers.iter().enumerate() {
        let debit: SourcePolicySnapshot = fixture
            .owner
            .source(index)
            .and_then(|source: crate::SourceHandle| source.policy_snapshot(*peer))
            .map_err(Failure::SourcePolicy)?;
        let revision: u64 = if jobs > 2 + index { 7 } else { 4 };
        assert_eq!(
            (debit.source().revision(), debit.endpoint().revision()),
            (revision, revision)
        );
    }
    assert_eq!(pair.second().is_none(), refusal.is_some());
    assert!(
        seen.windows(2)
            .all(|adjacent: &[PeerSeries]| adjacent[0][2].sending <= adjacent[1][0].received)
    );
    for (turn, pass) in [Some(first), pair.second()]
        .into_iter()
        .flatten()
        .enumerate()
    {
        assert_eq!(pass.population(), 2);
        assert_eq!(pass.power_unregistration_error(), close);
        assert_eq!(pass.quorum_status().map(|(q, _)| q), Some(quorum));
        assert!(pass.idle_interruption().is_none());
        for (index, series) in pass.series().iter().enumerate() {
            let position: &crate::SourceConfigurationSnapshot = &fixture.positions[index];
            assert!(series.configuration().same_configuration(position));
            check_udp_series(
                series,
                seen.get(2 * turn + index).ok_or(Failure::Control)?,
                false,
                None,
            )?;
            let slot: MutexGuard<'_, SourceHistory> = fixture
                .owner
                .history_slot(position)
                .map_err(Failure::SourcePolicy)?;
            let current: bool = turn == 1
                || pair
                    .second()
                    .is_none_or(|next: &crate::ManagedProtectedCatalogueReport| {
                        next.series().len() <= index
                    });
            assert_eq!(series.evidence().is_some(), edge != QuorumEdge::Unmapped);
            assert_eq!(
                series.supplied_history(&slot),
                current && edge != QuorumEdge::Unmapped
            );
            if edge == QuorumEdge::Unmapped {
                assert!(slot.committed().is_none());
            }
        }
    }
    fixture.quiet()?;
    if let Some(reason) = refusal {
        assert_eq!(first.operator_decision(), Some(Err(reason)));
        assert!(first.combined_estimate().is_none() && pair.intermediate_decision(1).is_none());
        return Ok(());
    }
    check_refresh_decisions(pair, edge, cutoff)
}

/// Check the initial estimate against both replacement decisions. The first
/// replacement must still refer to the original position at index one.
/// # Errors
/// Reject any missing or unexpected refusal or observation.
/// # Panics
/// Detect changed roles, incorrect update credit or a late comparison.
fn check_refresh_decisions(
    pair: &crate::ManagedProtectedCataloguePairReport,
    edge: QuorumEdge,
    cutoff: Instant,
) -> Result<(), Failure> {
    use crate::ProtectedHistoryError::Deadline;
    let first: &crate::ManagedProtectedCatalogueReport = pair.first();
    let initial: crate::ProtectedOperatorObservation = first
        .operator_decision()
        .ok_or(Failure::Control)?
        .map_err(|_| Failure::Control)?;
    let leader: usize = first
        .combined_estimate()
        .ok_or(Failure::Control)?
        .principal_position();
    assert!(std::ptr::eq(
        first.initial_principal().ok_or(Failure::Control)?,
        first.series().get(leader).ok_or(Failure::Control)?
    ));
    check_earned_estimate(&initial, None, leader, cutoff)?;
    let next: &crate::ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let interim: &crate::ProtectedOperatorObservation =
        pair.intermediate_decision(1).ok_or(Failure::Control)?;
    check_earned_estimate(interim, Some(0), leader, cutoff)?;
    assert!(initial.checked_at() <= interim.projected_at());
    let mut members = pair.intermediate_members(1).ok_or(Failure::Control)?;
    for original in [next.series().first(), first.series().get(1)] {
        let (actual, role): (
            &crate::ManagedProtectedSeriesReport,
            time_core::FixturePositionRole,
        ) = members.next().ok_or(Failure::Control)?;
        assert!(std::ptr::eq(actual, original.ok_or(Failure::Control)?));
        assert_eq!(role, time_core::FixturePositionRole::OuterSupporter);
    }
    assert!(members.next().is_none());
    if matches!(edge, QuorumEdge::Abnormal | QuorumEdge::Submission) {
        use crate::nts_ke_experiment::RunFailed;
        assert_eq!(next.series().len(), 1);
        assert!(matches!(
            (
                edge,
                next.interruption()
                    .map(SourceProtectedProbeFailure::run_failure)
            ),
            (QuorumEdge::Abnormal, Some(RunFailed::Abnormal(_)))
                | (QuorumEdge::Submission, Some(RunFailed::Submission(_)))
        ));
        assert!(matches!(next.operator_decision(), Some(Err(_))));
        assert!(next.combined_estimate().is_none());
    } else {
        assert!(next.interruption().is_none());
        assert_eq!(next.series().len(), 2);
        if edge == QuorumEdge::Cutoff {
            assert_eq!(next.operator_decision(), Some(Err(Deadline)));
            assert!(next.combined_estimate().is_none());
        } else {
            let decision: crate::ProtectedOperatorObservation = next
                .operator_decision()
                .ok_or(Failure::Control)?
                .map_err(|_| Failure::Control)?;
            check_earned_estimate(&decision, Some(1), leader, cutoff)?;
            assert!(interim.checked_at() <= decision.projected_at());
            assert_eq!(
                next.combined_estimate(),
                decision
                    .reference_update()
                    .and_then(time_core::FixtureReferenceUpdate::estimate)
            );
        }
    }
    Ok(())
}

/// Preserve correlation while selecting a constant phase for agreement
/// or a sealed, non-collinear middle reply for weighted combination.
/// # Errors
/// Preserve peer errors and refusal of any request.
fn serve_agreeing(peer: &UdpSocket, renewal: bool) -> Result<PeerSeries, Failure> {
    use super::history_worker::{FORWARD_PULSE, NEWEST_QUALITY_REPLY};
    let middle: &[u8] = if renewal {
        FORWARD_PULSE
    } else {
        NEWEST_QUALITY_REPLY
    };
    crate::nts_ke_experiment::datagram::tests::serve_with_middle(peer, middle, false)
}

/// Serve only the expected requests and join the peer before reading the result.
/// # Errors
/// Preserve peer setup, join and packet errors.
/// # Panics
/// A changed request, failed claim or missing renewal packet fails this control.
fn observe_quorum(
    fixture: &QuorumPeers,
    driver: &mut ControlledCadence<'_>,
    (clock, request): (&ControlledCadenceClock, Option<CadenceRequest<'_>>),
    window: Range<Instant>,
    (horizon, quorum, renewal): (MonotonicDurationNs, ConfiguredQuorum, Option<Renewal>),
    owners: TurnOwners,
    edge: QuorumEdge,
) -> Result<Vec<PeerSeries>, Failure> {
    let Range { start, end: cutoff }: Range<Instant> = window;
    std::thread::scope(|scope| -> Result<Vec<PeerSeries>, Failure> {
        let peer: std::thread::ScopedJoinHandle<'_, Result<Vec<PeerSeries>, Failure>> =
            std::thread::Builder::new()
                .spawn_scoped(scope, || {
                    let renew: bool = renewal.is_some()
                        && quorum.value() == 2
                        && !matches!(edge, QuorumEdge::Distance | QuorumEdge::Unmapped);
                    let jobs: usize = if renew { 4 } else { 2 };
                    let expected: usize = jobs - usize::from(edge == QuorumEdge::Submission);
                    let mut seen: Vec<PeerSeries> = Vec::with_capacity(expected);
                    for (peer, _) in fixture.peers.iter().cycle().take(expected) {
                        seen.push(serve_agreeing(peer, renewal.is_some())?);
                    }
                    Ok(seen)
                })
                .map_err(|_| Failure::Control)?;
        let status: CadenceTrigger = if let Some(settings) = renewal {
            driver.trigger_refresh_for_test(
                (clock, request),
                &fixture.owner,
                &fixture.positions,
                (horizon, quorum),
                settings,
                |owner, all, limit, span, setting, rules, maximum| {
                    assert_eq!((limit, span, setting), (cutoff, horizon, quorum));
                    assert!(std::ptr::eq(all, fixture.positions.as_slice()));
                    fixture.acquire(
                        owner,
                        all,
                        start..limit,
                        (span, setting, Some((rules, maximum))),
                        owners,
                        edge,
                    )
                },
            )
        } else {
            driver.trigger_quorum_for_test(
                clock,
                &fixture.owner,
                &fixture.positions,
                horizon,
                quorum,
                |owner, all, limit, span, setting| {
                    assert_eq!((limit, span, setting), (cutoff, horizon, quorum));
                    assert!(std::ptr::eq(all, fixture.positions.as_slice()));
                    fixture
                        .acquire(
                            owner,
                            all,
                            start..limit,
                            (span, setting, None),
                            owners,
                            edge,
                        )
                        .map(crate::ManagedProtectedCataloguePairReport::into_single)
                },
            )
        };
        assert_eq!(status, CadenceTrigger::Claimed);
        let observed: Result<Vec<PeerSeries>, Failure> =
            peer.join().map_err(|_| Failure::Control)?;
        if let Some(CadenceRoundOutcome::ProtectedRefresh(result)) = driver.round_outcome()
            && let Ok(pair) = result.as_ref()
        {
            assert!(
                observed.is_ok(),
                "incomplete exchange, opening refusal {:?}, refresh refusal {:?}",
                pair.first().operator_decision().and_then(Result::err),
                pair.second()
                    .and_then(crate::ManagedProtectedCatalogueReport::operator_decision)
                    .and_then(Result::err)
            );
        }
        observed
    })
}

/// Exercise the timer and the installed owner's explicit request on the
/// same comparison. Only the last mode can spend before the scheduled tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CatalogueTurn {
    /// Compare once when due.
    Quorum,
    /// Compare and renew when due.
    Refresh,
    /// Compare and renew on a fresh request.
    Request,
}

/// Challenge the real refresh entry while the installed claim is unavailable.
/// # Panics
/// Any invocation or change to the installed state fails the control.
fn refuse_refresh(
    fixture: &QuorumPeers,
    driver: &mut ControlledCadence<'_>,
    (clock, request): (&ControlledCadenceClock, Option<CadenceRequest<'_>>),
    selection: (MonotonicDurationNs, ConfiguredQuorum),
    settings: Renewal,
    expected: CadenceTrigger,
) {
    let before: Result<CadenceStatus, CadenceRefusal> = driver.status(clock);
    let actual: CadenceTrigger = driver.trigger_refresh_for_test(
        (clock, request),
        &fixture.owner,
        &fixture.positions,
        selection,
        settings,
        |_, _, _, _, _, _, _| std::panic::resume_unwind(Box::new("unexpected refresh")),
    );
    assert_eq!(actual, expected);
    assert_eq!(driver.status(clock), before);
}

/// Keep the exact request intact across refusals and resume only that hold.
/// # Errors
/// Preserve failures to pause, resume or inspect the original sources.
/// # Panics
/// An entered callback or a debit before admission fails the control.
fn hold_refresh(
    fixture: &QuorumPeers,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    (issuer, update): CadenceRequest<'_>,
    selection: (MonotonicDurationNs, ConfiguredQuorum),
    settings: Renewal,
) -> Result<(), Failure> {
    let foreign: CadencePolicyIssuer = CadencePolicyIssuer::isolated();
    refuse_refresh(
        fixture,
        driver,
        (clock, None),
        selection,
        settings,
        CadenceTrigger::Early,
    );
    refuse_refresh(
        fixture,
        driver,
        (clock, Some((&foreign, update))),
        selection,
        settings,
        CadenceTrigger::Unreconciled,
    );
    let hold: CadenceHold = driver
        .defer(issuer, update, clock, CadenceDeferral::Pause)
        .map_err(|_| Failure::Control)?;
    refuse_refresh(
        fixture,
        driver,
        (clock, Some((issuer, update))),
        selection,
        settings,
        CadenceTrigger::Deferred,
    );
    driver
        .resume(issuer, update, clock, &hold)
        .map_err(|_| Failure::Control)?;
    for (index, (_, peer)) in fixture.peers.iter().enumerate() {
        let member: crate::SourceHandle =
            fixture.owner.source(index).map_err(Failure::SourcePolicy)?;
        assert!(matches!(
            member.policy_snapshot(*peer),
            Err(SourcePolicyError::UnknownEndpoint)
        ));
    }
    Ok(())
}

/// Check the spent occurrence and each measured position against the
/// packets observed by the peers, even after schedule replacement.
/// # Errors
/// Reject changed report kinds or inconsistent evidence.
/// # Panics
/// A shifted claim, missing receipt or invented vote fails the control.
fn check_catalogue_turn(
    fixture: &QuorumPeers,
    receipt: CadenceRoundReceipt,
    seen: &[PeerSeries],
    (quorum, action): (ConfiguredQuorum, CatalogueTurn),
    edge: QuorumEdge,
    window: Range<Instant>,
    due: Instant,
) -> Result<(), Failure> {
    let Range { start, end: cutoff }: Range<Instant> = window;
    assert_eq!(
        (receipt.due(), receipt.claim_reading(), receipt.cutoff()),
        (due, start, cutoff)
    );
    if action == CatalogueTurn::Request {
        let arrival: Instant = seen.first().ok_or(Failure::Control)?[0].received;
        assert!(
            start <= arrival && arrival < due,
            "first packet outside requested window {edge:?}"
        );
    }
    match receipt.into_outcome() {
        CadenceRoundOutcome::ProtectedQuorum(result) if action == CatalogueTurn::Quorum => {
            check_quorum_pass(
                fixture,
                &(*result).map_err(|_| Failure::Control)?,
                seen,
                quorum,
                edge,
            )
        }
        CadenceRoundOutcome::ProtectedRefresh(result) if action != CatalogueTurn::Quorum => {
            check_refresh(
                fixture,
                &(*result).map_err(|_| Failure::Control)?,
                seen,
                quorum,
                edge,
                cutoff,
            )
        }
        _ => Err(Failure::Control),
    }
}

/// Replace the spent schedule and require exactly one original receipt.
/// # Errors
/// Preserve time, issuer and activation failures, including a lost result.
/// # Panics
/// Reject more than one receipt for the same acquisition.
fn replace_catalogue_turn(
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    (issuer, update): (&mut CadencePolicyIssuer, &CadenceUpdate),
    cutoff: Instant,
) -> Result<CadenceRoundReceipt, Failure> {
    let later: Instant = cutoff
        .checked_add(Duration::from_secs(1))
        .ok_or(Failure::Deadline)?;
    let next: CadenceUpdate = issuer
        .issue(
            clock,
            Some(NonZeroU64::MIN),
            NonZeroU64::MIN.checked_add(1).ok_or(Failure::Control)?,
            CadenceTiming::new(clock, Duration::from_secs(180), cutoff, later)
                .map_err(|_| Failure::Control)?,
        )
        .map_err(|_| Failure::Control)?;
    let receipt: CadenceRoundReceipt =
        activate_schedule(issuer, driver, clock, &next, Some(update))?.ok_or(Failure::Control)?;
    assert!(driver.take_round_receipt().is_none());
    Ok(receipt)
}

/// Check that neither alternate trigger can reuse a protected claim.
/// # Errors
/// Preserve address setup failure.
/// # Panics
/// Fail on an extra claim or an incorrectly released reservation.
fn check_other_triggers(
    fixture: &QuorumPeers,
    driver: &mut ControlledCadence<'_>,
    clock: &ControlledCadenceClock,
    expected: CadenceTrigger,
) -> Result<(), Failure> {
    let plain: crate::AddressRoundConfig =
        crate::AddressRoundConfig::new(&[fixture.peers[0].1], WAIT, WAIT)
            .map_err(|_| Failure::Control)?;
    assert_eq!(driver.trigger(clock, plain), expected);
    assert_eq!(
        driver.trigger_series_for_test(clock, &fixture.owner, refuse_unexpected),
        expected
    );
    Ok(())
}

/// One schedule claims both sources. Only the socket owner observes request
/// authentication and the number of submitted datagrams.
/// # Errors
/// Preserve timing, thread, setup or transport errors.
/// # Panics
/// Reject an early release, replay, missing receipt or a displaced job.
fn run_quorum_turn(
    owners: TurnOwners,
    edge: QuorumEdge,
    minimum: u8,
    action: CatalogueTurn,
) -> Result<(), Failure> {
    let fixture: QuorumPeers = QuorumPeers::new()?;
    let source: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let (horizon, quorum): (MonotonicDurationNs, ConfiguredQuorum) = quorum_settings(minimum)?;
    let renewal: Option<Renewal> = match action {
        CatalogueTurn::Quorum => None,
        CatalogueTurn::Refresh | CatalogueTurn::Request => Some(renewal_settings(edge)?),
    };
    let start: Instant = Instant::now();
    let due: Instant = if action == CatalogueTurn::Request {
        start
            .checked_add(Duration::from_secs(5))
            .ok_or(Failure::Deadline)?
    } else {
        start
    };
    let cutoff: Instant = start
        .checked_add(Duration::from_secs(15))
        .ok_or(Failure::Deadline)?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, start);
    let original: &crate::SourceConfigurationSnapshot = &fixture.positions[0];
    let (mut issuer, mut driver, update): Schedule<'_> =
        scheduled(&source, original, &controls, &clock, due..cutoff)?;
    let request: Option<CadenceRequest<'_>> =
        (action == CatalogueTurn::Request).then_some((&issuer, &update));
    if let Some(current) = request {
        hold_refresh(
            &fixture,
            &mut driver,
            &clock,
            current,
            (horizon, quorum),
            renewal.ok_or(Failure::Control)?,
        )?;
    }
    let seen: Vec<PeerSeries> = observe_quorum(
        &fixture,
        &mut driver,
        (&clock, request),
        start..cutoff,
        (horizon, quorum, renewal),
        owners,
        edge,
    )?;
    let held: bool = matches!(edge, QuorumEdge::Abnormal | QuorumEdge::Close);
    let second: CadenceTrigger = if held {
        CadenceTrigger::RoundInFlight
    } else {
        CadenceTrigger::AlreadyClaimed
    };
    if let Some(current) = request {
        refuse_refresh(
            &fixture,
            &mut driver,
            (&clock, Some(current)),
            (horizon, quorum),
            renewal.ok_or(Failure::Control)?,
            second,
        );
    }
    check_other_triggers(&fixture, &mut driver, &clock, second)?;
    let receipt: CadenceRoundReceipt =
        replace_catalogue_turn(&mut driver, &clock, (&mut issuer, &update), cutoff)?;
    check_catalogue_turn(
        &fixture,
        receipt,
        &seen,
        (quorum, action),
        edge,
        start..cutoff,
        due,
    )?;
    let (_, mut another, _): Schedule<'_> =
        scheduled(&source, original, &controls, &clock, start..cutoff)?;
    assert_eq!(
        another.trigger_quorum_for_test(
            &clock,
            &fixture.owner,
            &fixture.positions,
            horizon,
            quorum,
            |_, _, _, _, _| Err(super::pair_preparation_refusal(Failure::Control))
        ),
        if held {
            CadenceTrigger::RoundInFlight
        } else {
            CadenceTrigger::Claimed
        }
    );
    Ok(())
}

/// An impossible saved minimum never falls back to the working group count.
/// # Errors
/// Preserve either turn's setup and I/O failure.
#[test]
fn cadence_compares_authenticated_operators() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    run_quorum_turn(
        (&SLOTS[0], &CLAIMS[0]),
        QuorumEdge::Complete,
        2,
        CatalogueTurn::Quorum,
    )?;
    run_quorum_turn(
        (&SLOTS[1], &CLAIMS[1]),
        QuorumEdge::Complete,
        3,
        CatalogueTurn::Quorum,
    )
}

/// Retain a partial population without reopening a frame on uncertain retirement.
/// # Errors
/// Preserve peer and observation failures from each isolated turn.
#[test]
fn cadence_retains_interrupted_population() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 3] = [const { WorkerSlot::new() }; 3];
    static CLAIMS: [ProcessAdmission; 3] = [const { ProcessAdmission::new() }; 3];
    let cases: [QuorumEdge; 3] = [
        QuorumEdge::Submission,
        QuorumEdge::Abnormal,
        QuorumEdge::Close,
    ];
    for ((slot, claim), edge) in SLOTS.iter().zip(&CLAIMS).zip(cases) {
        run_quorum_turn((slot, claim), edge, 2, CatalogueTurn::Quorum)?;
    }
    Ok(())
}

/// Two operators contribute real triplets and renew in installation order.
/// # Errors
/// Propagate peer, timing, acquisition and comparison setup failures.
#[test]
fn cadence_renews_operator_estimate() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let edge: QuorumEdge = QuorumEdge::Complete;
    run_quorum_turn((&SLOTS[0], &CLAIMS[0]), edge, 2, CatalogueTurn::Refresh)?;
    run_quorum_turn((&SLOTS[1], &CLAIMS[1]), edge, 2, CatalogueTurn::Request)
}

/// Change only the saved quorum, declared distance ceiling or mapping supply.
/// # Errors
/// Preserve failures outside the selected initial comparison refusal.
#[test]
fn cadence_rejects_unsupported_refresh() -> Result<(), Failure> {
    use CatalogueTurn::{Refresh, Request};
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static CLAIMS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    let cases: [(QuorumEdge, u8); 3] = [
        (QuorumEdge::Complete, 3),
        (QuorumEdge::Distance, 2),
        (QuorumEdge::Unmapped, 2),
    ];
    for ((slot, claim), (edge, q, action)) in SLOTS.iter().zip(&CLAIMS).zip(
        cases
            .into_iter()
            .flat_map(|(edge, q): (QuorumEdge, u8)| [(edge, q, Refresh), (edge, q, Request)]),
    ) {
        run_quorum_turn((slot, claim), edge, q, action)?;
    }
    Ok(())
}

/// Ordinary refusal before the last submission and abnormal retirement
/// preserve the first comparison but differ at the next frame claim.
/// # Errors
/// Preserve unrelated fixture or worker errors.
#[test]
fn cadence_retains_first_estimate_on_interruption() -> Result<(), Failure> {
    use CatalogueTurn::{Refresh, Request};
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static CLAIMS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
    let cases: [QuorumEdge; 3] = [
        QuorumEdge::Submission,
        QuorumEdge::Abnormal,
        QuorumEdge::Close,
    ];
    for ((slot, claim), (edge, action)) in SLOTS.iter().zip(&CLAIMS).zip(
        cases
            .into_iter()
            .flat_map(|edge: QuorumEdge| [(edge, Refresh), (edge, Request)]),
    ) {
        run_quorum_turn((slot, claim), edge, 2, action)?;
    }
    Ok(())
}

/// The final comparison cannot borrow the displaced schedule's later cutoff.
/// # Errors
/// Preserve peer, fixture and worker refusals.
#[test]
fn cadence_preserves_prior_estimates_at_cutoff() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let edge: QuorumEdge = QuorumEdge::Cutoff;
    run_quorum_turn((&SLOT, &CLAIM), edge, 2, CatalogueTurn::Refresh)
}

impl QuorumPeers {
    /// Let B use A's restricted UDP endpoint, alone or beside B's own.
    /// The same operator label keeps the independent overlap guard applicable.
    /// # Errors
    /// Preserve setup and revision refusals.
    fn share_endpoint(&mut self, mixed: bool) -> Result<(), Failure> {
        let endpoints: [SocketAddr; 2] = [self.peers[0].1, self.peers[1].1];
        self.install_routes(if mixed { &endpoints } else { &endpoints[..1] })
    }

    /// Keep B's original KE address when changing its installed UDP set.
    /// # Errors
    /// Preserve setup and revision refusals.
    fn install_routes(&mut self, endpoints: &[SocketAddr]) -> Result<(), Failure> {
        let addresses: crate::SourceAddressSet =
            crate::SourceAddressSet::new(endpoints).map_err(Failure::SourcePolicy)?;
        let target: crate::KePreviewTarget = crate::KePreviewTarget::for_catalogue(
            SocketAddr::new(self.peers[1].1.ip(), 4461),
            "Time.Example",
            self.positions[0].declared_operator(),
        )
        .map_err(|_| Failure::Arguments)?;
        let changed: crate::SourceConfigurationSnapshot = self
            .owner
            .replace_ke_preview_configuration(&self.positions[1], addresses, target)
            .map_err(Failure::SourcePolicy)?;
        self.positions[1] = self
            .owner
            .replace_source_scale(&changed, SourceScale::UnsmearedUtc)
            .map_err(Failure::SourcePolicy)?;
        Ok(())
    }

    /// Require no worker or packet on a refused maintenance claim. Only
    /// the late case may reach the adapter and change B's policy.
    /// # Errors
    /// Preserve policy setup or issuer failure.
    /// # Panics
    /// Reject the wrong refusal stage, history mutation or reusable claim.
    fn refuse_maintenance(
        &self,
        roster: &[crate::SourceConfigurationSnapshot],
        selected: &crate::SourceConfigurationSnapshot,
        error: SourcePolicyError,
        restrict_after_check: bool,
    ) -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        let source: crate::SourceHandle = self.owner.source(0).map_err(Failure::SourcePolicy)?;
        let controls: crate::ControlSchedule =
            crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
        let due: Instant = Instant::now();
        let cutoff: Instant = due.checked_add(WAIT).ok_or(Failure::Deadline)?;
        let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
        let (_, mut driver, _): Schedule<'_> =
            scheduled(&source, &roster[0], &controls, &clock, due..cutoff)?;
        let mut reached: bool = false;
        let status: CadenceTrigger = driver.trigger_maintenance_for_test(
            &clock,
            &self.owner,
            roster,
            selected,
            |owner, original, limit| {
                assert!(restrict_after_check && original.original().same_configuration(selected));
                reached = true;
                let second: crate::SourceHandle = owner
                    .source(1)
                    .map_err(SourceProtectedProbeFailure::from_source_policy)?;
                restrict_at_publication(&second, self.peers[1].1)
                    .map_err(SourceProtectedProbeFailure::from_source_policy)?;
                refuse_submission(owner, original, limit, &SLOT)
            },
        );
        assert_eq!(status, CadenceTrigger::Claimed);
        assert_eq!(reached, restrict_after_check);
        let Some(CadenceRoundOutcome::ProtectedSeries(result)) = driver.round_outcome() else {
            return Err(Failure::Control);
        };
        assert_eq!(
            result
                .as_ref()
                .as_ref()
                .err()
                .and_then(SourceProtectedProbeFailure::source_policy_error),
            Some(error)
        );
        assert_eq!(
            driver.trigger_series_for_test(&clock, &self.owner, refuse_unexpected),
            CadenceTrigger::AlreadyClaimed
        );
        self.unused()
    }
}

/// Seed a policy refusal at A. Require the old full pass still to refuse.
/// Observe only the independently selected B, including its actual Core rows.
/// # Errors
/// Preserve setup, worker, observation and peer errors.
/// # Panics
/// Detect extra attempts, changes to A, replay or unconfirmed close release.
fn maintain_second(
    owners: TurnOwners,
    mixed: bool,
    close: Option<std::num::NonZeroU32>,
) -> Result<(), Failure> {
    use super::history_worker::{SeriesTrial, probe_udp};

    let before: Instant = Instant::now();
    let mut fixture: QuorumPeers = QuorumPeers::new()?;
    if mixed {
        fixture.share_endpoint(true)?;
    }
    let anchor: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    let denied: SocketAddr = fixture.peers[0].1;
    seed_restriction(&anchor, denied, if mixed { *b"RSTR" } else { *b"DENY" })
        .map_err(Failure::SourcePolicy)?;
    let prior: SourcePolicySnapshot = anchor
        .policy_snapshot(denied)
        .map_err(Failure::SourcePolicy)?;
    let roster: &[crate::SourceConfigurationSnapshot; 2] = &fixture.positions;
    assert_eq!(
        fixture.owner.check_protected_catalogue(roster),
        Err(SourcePolicyError::Disabled)
    );
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let due: Instant = Instant::now();
    let cutoff: Instant = due
        .checked_add(Duration::from_secs(15))
        .ok_or(Failure::Deadline)?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let (_, mut driver, _): Schedule<'_> =
        scheduled(&anchor, &roster[0], &controls, &clock, due..cutoff)?;
    let seen: PeerSeries = std::thread::scope(|scope| -> Result<PeerSeries, Failure> {
        let peer: std::thread::ScopedJoinHandle<'_, Result<PeerSeries, Failure>> =
            std::thread::Builder::new()
                .spawn_scoped(scope, || serve_series(&fixture.peers[1].0, true))
                .map_err(|_| Failure::Control)?;
        let status: CadenceTrigger = driver.trigger_maintenance_for_test(
            &clock,
            &fixture.owner,
            roster,
            &roster[1],
            |owner, selected, limit| {
                let installed: &crate::SourcePolicyAuthority = &fixture.owner;
                assert!(std::ptr::eq(owner, installed));
                assert!(matches!(selected, AcquisitionTarget::Maintenance(_)));
                assert!(selected.original().same_configuration(&roster[1]));
                assert_eq!(limit, cutoff);
                probe_udp(
                    owner,
                    selected,
                    (before..=due, due, limit),
                    fixture.peers[1].1,
                    owners,
                    SeriesTrial::Healthy,
                    close,
                )
            },
        );
        assert_eq!(status, CadenceTrigger::Claimed);
        peer.join().map_err(|_| Failure::Control)?
    })?;
    assert_eq!(
        driver.trigger_series_for_test(&clock, &fixture.owner, refuse_unexpected),
        if close.is_some() {
            CadenceTrigger::RoundInFlight
        } else {
            CadenceTrigger::AlreadyClaimed
        }
    );
    let receipt: CadenceRoundReceipt = driver.take_round_receipt().ok_or(Failure::Control)?;
    assert!(driver.take_round_receipt().is_none());
    let CadenceRoundOutcome::ProtectedSeries(result) = receipt.into_outcome() else {
        return Err(Failure::Control);
    };
    let report: crate::ManagedProtectedSeriesReport = (*result).map_err(|_| Failure::Control)?;
    check_udp_series(&report, &seen, true, close)?;
    assert!(report.configuration().same_configuration(&roster[1]));
    check_maintenance_records(&fixture, &anchor, &prior)
}

/// Check retained restriction revisions and the absence of any attempt at A.
/// # Errors
/// Preserve record and history-slot errors.
/// # Panics
/// Detect a reset, unpaid send or change to either restricted record.
fn check_maintenance_records(
    fixture: &QuorumPeers,
    anchor: &crate::SourceHandle,
    prior: &SourcePolicySnapshot,
) -> Result<(), Failure> {
    let second: crate::SourceHandle = fixture.owner.source(1).map_err(Failure::SourcePolicy)?;
    let debit: SourcePolicySnapshot = second
        .policy_snapshot(fixture.peers[1].1)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(
        (debit.source().revision(), debit.endpoint().revision()),
        (4, 4)
    );
    assert!(debit.source().floor().is_some() && debit.endpoint().floor().is_some());
    let roster: &[crate::SourceConfigurationSnapshot; 2] = &fixture.positions;
    let denied: SocketAddr = fixture.peers[0].1;
    let after: SourcePolicySnapshot = anchor
        .policy_snapshot(denied)
        .map_err(Failure::SourcePolicy)?;
    for (old, current) in [
        (prior.source(), after.source()),
        (prior.endpoint(), after.endpoint()),
    ] {
        assert!(old.refused() && current.refused());
        assert_eq!(current.revision(), old.revision());
        assert_eq!(current.floor(), old.floor());
        assert_eq!(current.interval(), old.interval());
    }
    let untouched: MutexGuard<'_, SourceHistory> = fixture
        .owner
        .history_slot(&roster[0])
        .map_err(Failure::SourcePolicy)?;
    assert!(
        untouched.committed().is_none() && !untouched.latest_attempt(&roster[0], NonZeroU64::MIN)
    );
    drop(untouched);
    fixture.quiet()
}

/// A direct and an inherited restriction both leave the independent route available.
/// # Errors
/// Propagate acquisition, publication and retirement failures.
#[test]
fn cadence_maintains_an_alternative_during_refusal() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    maintain_second((&SLOTS[0], &CLAIMS[0]), false, None)?;
    maintain_second(
        (&SLOTS[1], &CLAIMS[1]),
        true,
        Some(std::num::NonZeroU32::MIN),
    )
}

/// Membership must be current before a disabled anchor can be ignored.
/// # Errors
/// Preserve fixture setup, scheduling or refusal errors.
#[test]
fn cadence_maintenance_validates_restricted_members() -> Result<(), Failure> {
    use SourcePolicyError::{ConfigurationChanged, Disabled, InvalidSelection};
    let mut fixture: QuorumPeers = QuorumPeers::new()?;
    let original: [crate::SourceConfigurationSnapshot; 2] = fixture.positions.clone();
    let repeated: [crate::SourceConfigurationSnapshot; 2] =
        [original[0].clone(), original[0].clone()];
    fixture.refuse_maintenance(&repeated, &original[0], InvalidSelection, false)?;
    let source: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    restrict_at_publication(&source, fixture.peers[0].1).map_err(Failure::SourcePolicy)?;
    let other: QuorumPeers = QuorumPeers::new()?;
    fixture.refuse_maintenance(&original, &other.positions[1], InvalidSelection, false)?;
    fixture.refuse_maintenance(&original, &original[0], Disabled, false)?;
    fixture.refuse_maintenance(&original[..1], &original[0], InvalidSelection, false)?;
    fixture.positions[0] = fixture
        .owner
        .replace_source_scale(&original[0], SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    fixture.refuse_maintenance(&original, &original[1], ConfigurationChanged, false)?;
    fixture.refuse_maintenance(&fixture.positions, &fixture.positions[0], Disabled, false)
}

/// A disabled endpoint alone cannot start KE. An active floor must leave
/// at least one representable send instant strictly before the cutoff.
/// # Errors
/// Preserve policy binding, reservation and timing failures.
/// # Panics
/// Detect treating deadline equality as a possible send.
#[test]
fn cadence_maintenance_respects_endpoint_scope() -> Result<(), Failure> {
    use crate::source_policy::{FixtureRequest, SourceBinding, fixture_send};
    let mut fixture: QuorumPeers = QuorumPeers::new()?;
    fixture.share_endpoint(false)?;
    let anchor: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    let second: crate::SourceHandle = fixture.owner.source(1).map_err(Failure::SourcePolicy)?;
    let denied: SocketAddr = fixture.peers[0].1;
    restrict_at_publication(&anchor, denied).map_err(Failure::SourcePolicy)?;
    assert!(
        !second
            .policy_snapshot(denied)
            .map_err(Failure::SourcePolicy)?
            .source()
            .refused()
    );
    fixture.refuse_maintenance(
        &fixture.positions,
        &fixture.positions[1],
        SourcePolicyError::Disabled,
        false,
    )?;
    let unreachable: SocketAddr = SocketAddr::from(([127, 0, 0, 2], denied.port()));
    fixture.install_routes(&[denied, unreachable])?;
    fixture.refuse_maintenance(
        &fixture.positions,
        &fixture.positions[1],
        SourcePolicyError::Disabled,
        false,
    )?;
    no_available_slot()?;
    fixture.share_endpoint(true)?;
    let peer: SocketAddr = fixture.peers[1].1;
    let binding: SourceBinding = second.bind(peer).map_err(Failure::SourcePolicy)?;
    let _request: FixtureRequest =
        fixture_send(&binding, &Arc::new(()), Instant::now()).map_err(Failure::SourcePolicy)?;
    let floor: Instant = second
        .policy_snapshot(peer)
        .map_err(Failure::SourcePolicy)?
        .endpoint()
        .floor()
        .ok_or(Failure::Control)?;
    let admission = |until: Instant| {
        fixture
            .owner
            .check_maintenance_source(&fixture.positions, &fixture.positions[1], until)
    };
    assert_eq!(admission(floor), Err(SourcePolicyError::NotDue));
    assert_eq!(
        admission(
            floor
                .checked_add(Duration::from_nanos(1))
                .ok_or(Failure::Deadline)?
        ),
        Ok(())
    );
    fixture.unused()
}

/// An unbound B cannot use a slot permanently occupied by A.
/// # Errors
/// Preserve installation, restriction and claim failures.
fn no_available_slot() -> Result<(), Failure> {
    let interval: Duration = Duration::from_secs(1);
    let limits: crate::SourcePolicyLimits =
        crate::SourcePolicyLimits::new(2, 1, interval, interval).map_err(Failure::SourcePolicy)?;
    let fixture: QuorumPeers = QuorumPeers::with_policy(
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?,
    )?;
    let anchor: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    restrict_at_publication(&anchor, fixture.peers[0].1).map_err(Failure::SourcePolicy)?;
    fixture.refuse_maintenance(
        &fixture.positions,
        &fixture.positions[1],
        SourcePolicyError::Capacity,
        false,
    )
}

/// Count real transport adapter entries under the current policy. No TCP
/// effect is allowed and no successful handshake is simulated.
/// # Errors
/// Propagate control construction failure.
/// # Panics
/// Detect bypass or a refusal with the wrong cause.
fn check_connect(config: &Config, expected: Result<(), Failure>) -> Result<(), Failure> {
    use crate::nts_ke_experiment::{Control, transport_fault::TransportIo};
    let control: Control = Control::new(Instant::now())?;
    let mut transport: TransportIo<'_> = TransportIo::new(config, &control);
    let mut calls: usize = 0;
    let result: Result<(), Failure> = transport.connect(|peer: SocketAddr, _: Duration| {
        assert_eq!(peer, config.peer);
        calls += 1;
        Ok(())
    });
    assert_eq!(result, expected);
    assert_eq!(calls, usize::from(expected.is_ok()));
    Ok(())
}

/// Disable E through A after issuing B's job. The negotiated-only control
/// does not preselect an endpoint. Maintenance needs a remaining route.
/// # Errors
/// Preserve fixture or transport setup failures.
fn check_late_alias(mixed: bool) -> Result<(), Failure> {
    let mut fixture: QuorumPeers = QuorumPeers::new()?;
    fixture.share_endpoint(mixed)?;
    let selected: &crate::SourceConfigurationSnapshot = &fixture.positions[1];
    let until: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    fixture
        .owner
        .check_maintenance_source(&fixture.positions, selected, until)
        .map_err(Failure::SourcePolicy)?;
    let config: Config = Config::from_managed_protected(
        AcquisitionTarget::Maintenance(selected)
            .authorize(&fixture.owner)
            .map_err(Failure::SourcePolicy)?,
    );
    let anchor: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    restrict_at_publication(&anchor, fixture.peers[0].1).map_err(Failure::SourcePolicy)?;
    check_connect(
        &config,
        if mixed {
            Ok(())
        } else {
            Err(Failure::SourcePolicy(SourcePolicyError::Disabled))
        },
    )?;
    let direct: Config = Config::from_managed_protected(
        fixture
            .owner
            .authorize_protected_ke(selected)
            .map_err(Failure::SourcePolicy)?,
    );
    check_connect(&direct, Ok(()))?;
    fixture.unused()
}

/// Check the 60-second KE job expiry within a longer scheduling allowance.
/// # Errors
/// Preserve fixture, policy and transport failures.
fn check_job_floor() -> Result<(), Failure> {
    use crate::source_policy::{FixtureRequest, SourceBinding, fixture_send};
    let interval: Duration = Duration::from_secs(90);
    let limits: crate::SourcePolicyLimits =
        crate::SourcePolicyLimits::new(2, 2, interval, interval).map_err(Failure::SourcePolicy)?;
    let fixture: QuorumPeers = QuorumPeers::with_policy(
        crate::source_policy::isolated_authority(limits).map_err(Failure::SourcePolicy)?,
    )?;
    let second: crate::SourceHandle = fixture.owner.source(1).map_err(Failure::SourcePolicy)?;
    let selected: &crate::SourceConfigurationSnapshot = &fixture.positions[1];
    let binding: SourceBinding = second
        .bind(fixture.peers[1].1)
        .map_err(Failure::SourcePolicy)?;
    let start: Instant = Instant::now();
    let _request: FixtureRequest =
        fixture_send(&binding, &Arc::new(()), start).map_err(Failure::SourcePolicy)?;
    let until: Instant = start
        .checked_add(Duration::from_secs(120))
        .ok_or(Failure::Deadline)?;
    fixture
        .owner
        .check_maintenance_source(&fixture.positions, selected, until)
        .map_err(Failure::SourcePolicy)?;
    let config: Config = Config::from_managed_protected(
        AcquisitionTarget::Maintenance(selected)
            .authorize(&fixture.owner)
            .map_err(Failure::SourcePolicy)?,
    );
    check_connect(
        &config,
        Err(Failure::SourcePolicy(SourcePolicyError::NotDue)),
    )?;
    fixture.unused()
}

/// A restriction arriving after the roster check must still veto the original job.
/// # Errors
/// Preserve an unexpected claim or attempt result.
#[test]
fn cadence_maintenance_rechecks_selected_policy() -> Result<(), Failure> {
    check_late_alias(false)?;
    check_late_alias(true)?;
    check_job_floor()?;
    let fixture: QuorumPeers = QuorumPeers::new()?;
    fixture.refuse_maintenance(
        &fixture.positions,
        &fixture.positions[1],
        SourcePolicyError::Disabled,
        true,
    )
}

/// The cadence anchor and the catalogue owner's tail checks must both succeed.
/// A valid prefix cannot register an observer on behalf of an absent or stale tail.
/// # Errors
/// Propagate source or timing setup failure.
/// # Panics
/// Any acquisition, history change or accepted substitution fails the control.
#[test]
fn cadence_binds_the_complete_catalogue() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let mut fixture: QuorumPeers = QuorumPeers::new()?;
    let source: crate::SourceHandle = fixture.owner.source(0).map_err(Failure::SourcePolicy)?;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let (horizon, quorum): (MonotonicDurationNs, ConfiguredQuorum) = quorum_settings(2)?;
    let due: Instant = Instant::now();
    let cutoff: Instant = due
        .checked_add(Duration::from_secs(15))
        .ok_or(Failure::Deadline)?;
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
    let [first, tail]: [crate::SourceConfigurationSnapshot; 2] = fixture.positions.clone();
    let stale: [crate::SourceConfigurationSnapshot; 2] = fixture.positions.clone();
    fixture.positions[1] = fixture
        .owner
        .replace_source_scale(&tail, SourceScale::Smeared)
        .map_err(Failure::SourcePolicy)?;
    let reversed: [crate::SourceConfigurationSnapshot; 2] =
        [fixture.positions[1].clone(), first.clone()];
    let repeated: [crate::SourceConfigurationSnapshot; 2] = [first.clone(), first.clone()];
    let cases: [(
        &[crate::SourceConfigurationSnapshot],
        Option<SourcePolicyError>,
    ); 5] = [
        (&[], None),
        (&reversed, None),
        (
            std::slice::from_ref(&first),
            Some(SourcePolicyError::InvalidSelection),
        ),
        (&repeated, Some(SourcePolicyError::InvalidSelection)),
        (&stale, Some(SourcePolicyError::ConfigurationChanged)),
    ];
    for (expected, error) in cases {
        let (_, mut driver, _): Schedule<'_> =
            scheduled(&source, &first, &controls, &clock, due..cutoff)?;
        let result: CadenceTrigger = driver.trigger_quorum_for_test(
            &clock,
            &fixture.owner,
            expected,
            horizon,
            quorum,
            |owner, all, limit, span, setting| {
                assert!(error.is_some() && std::ptr::eq(all, expected));
                fixture
                    .acquire(
                        owner,
                        all,
                        due..limit,
                        (span, setting, None),
                        (&SLOT, &CLAIM),
                        QuorumEdge::Preflight,
                    )
                    .map(crate::ManagedProtectedCataloguePairReport::into_single)
            },
        );
        assert_eq!(result, CadenceTrigger::Claimed);
        match driver.round_outcome() {
            Some(CadenceRoundOutcome::SourceRefused(SourcePolicyError::ConfigurationChanged)) => {
                assert!(error.is_none());
            }
            Some(CadenceRoundOutcome::ProtectedQuorum(report)) => {
                let refusal: &SourceProtectedProbeFailure =
                    report.as_ref().as_ref().err().ok_or(Failure::Control)?;
                assert_eq!(refusal.source_policy_error(), error);
            }
            _ => return Err(Failure::Control),
        }
    }
    // A currently valid catalogue can still differ from the installed anchor.
    fixture.positions[0] = fixture
        .owner
        .replace_source_scale(&first, SourceScale::Smeared)
        .map_err(Failure::SourcePolicy)?;
    let (_, mut held, _): Schedule<'_> =
        scheduled(&source, &first, &controls, &clock, due..cutoff)?;
    assert_eq!(
        held.trigger_quorum_for_test(
            &clock,
            &fixture.owner,
            &fixture.positions,
            horizon,
            quorum,
            |_, _, _, _, _| Err(super::pair_preparation_refusal(Failure::Control)),
        ),
        CadenceTrigger::Claimed
    );
    assert!(matches!(
        held.round_outcome(),
        Some(CadenceRoundOutcome::SourceRefused(
            SourcePolicyError::ConfigurationChanged
        ))
    ));
    fixture.unused()
}

/// An unexpected adapter call would turn a pre-entry refusal into a
/// protected outcome and thus fail the caller's independent check.
/// # Errors
/// Always return an inert failure without obtaining a worker.
fn refuse_unexpected(
    _: &crate::SourcePolicyAuthority,
    _: &crate::SourceConfigurationSnapshot,
    _: Instant,
) -> Result<crate::ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
    Err(super::pair_preparation_refusal(Failure::Control))
}

/// Refuse before submission, retaining the real authorization, reservation
/// and observer close whenever preparation reaches them.
/// # Errors
/// Return the original source refusal or an injected submission failure.
fn refuse_submission(
    owner: &crate::SourcePolicyAuthority,
    definition: AcquisitionTarget<'_>,
    limit: Instant,
    slot: &'static WorkerSlot,
) -> Result<crate::ManagedProtectedSeriesReport, SourceProtectedProbeFailure> {
    owner.invoke_series_for_test(
        (definition, None),
        limit,
        slot,
        |_| Ok(|| Err(std::num::NonZeroU32::MIN)),
        |_, _| Err(crate::nts_ke_experiment::job::SubmitError::Control),
        crate::nts_ke_experiment::unmodified_receiving,
    )
}

/// Read each schedule once. The live clock has already passed the old cutoff,
/// including when the controlled reading still has one tick left.
/// # Errors
/// Propagate schedule and observation failures.
/// # Panics
/// Only the two due readings inside the live window may reach submission.
fn check_protected_edges(
    policy: &LoopbackSource,
    controls: &crate::ControlSchedule,
) -> Result<(), Failure> {
    let tick: Duration = Duration::from_nanos(1);
    let elapsed: Instant = Instant::now();
    let due: Instant = elapsed.checked_sub(WAIT).ok_or(Failure::Deadline)?;
    let live: Instant = elapsed.checked_add(WAIT).ok_or(Failure::Deadline)?;
    let early: Instant = due.checked_sub(tick).ok_or(Failure::Deadline)?;
    for (reading, end, called) in [
        (early, live, false),
        (due, live, true),
        (due.checked_add(tick).ok_or(Failure::Deadline)?, live, true),
        (
            elapsed.checked_sub(tick).ok_or(Failure::Deadline)?,
            elapsed,
            false,
        ),
        (elapsed, elapsed, false),
        (
            elapsed.checked_add(tick).ok_or(Failure::Deadline)?,
            elapsed,
            false,
        ),
    ] {
        let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
        let (_, mut driver, _): Schedule<'_> =
            scheduled(&policy.source, &policy.expected, controls, &clock, due..end)?;
        clock.advance_to(reading).map_err(|_| Failure::Control)?;
        let mut submitted: bool = false;
        let trigger: CadenceTrigger = driver.trigger_series_for_test(
            &clock,
            &policy.authority,
            |owner, definition, cutoff| {
                assert_eq!(cutoff, end);
                submitted = true;
                refuse_unexpected(owner, definition, cutoff)
            },
        );
        assert_eq!(
            trigger,
            if reading == early {
                CadenceTrigger::Early
            } else {
                CadenceTrigger::Claimed
            }
        );
        assert_eq!(submitted, called);
        assert_eq!(
            matches!(
                driver.round_outcome(),
                Some(CadenceRoundOutcome::CutoffElapsed)
            ),
            end == elapsed
        );
    }
    Ok(())
}

/// An early or foreign clock cannot claim. A spent source, timer or
/// deadline refusal never becomes a new transport opportunity.
/// # Errors
/// Preserve unexpected setup and custody failures.
/// # Panics
/// Detect a bypass taking an attempt or calling the protected adapter.
#[test]
fn cadence_preserves_protected_start_refusals() -> Result<(), Failure> {
    let mut fixture: Fixture = Fixture::new()?;
    let policy: &LoopbackSource = &fixture.installed;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let cutoff: Instant = Instant::now();
    let due: Instant = cutoff.checked_sub(WAIT).ok_or(Failure::Deadline)?;
    let early: Instant = due
        .checked_sub(Duration::from_nanos(1))
        .ok_or(Failure::Deadline)?;
    let mut clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, early);
    let other: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, cutoff);
    let (_, mut driver, _): Schedule<'_> = scheduled(
        &policy.source,
        &policy.expected,
        &controls,
        &clock,
        due..cutoff,
    )?;
    assert_eq!(
        driver.trigger_series_for_test(&other, &policy.authority, refuse_unexpected),
        CadenceTrigger::FrameUnavailable
    );
    assert_eq!(
        driver.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::Early
    );
    // The fixture has reached its due instant but real time has already
    // consumed the cutoff. No observer, source or adapter work may start.
    clock.advance_to(due).map_err(|_| Failure::Control)?;
    let (_, mut expired, _): Schedule<'_> = scheduled(
        &policy.source,
        &policy.expected,
        &controls,
        &clock,
        due..cutoff,
    )?;
    assert_eq!(
        expired.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::Claimed
    );
    assert!(matches!(
        expired.round_outcome(),
        Some(CadenceRoundOutcome::CutoffElapsed)
    ));
    // Conversely the clock cannot spend work against a future reading.
    let future: Instant = cutoff
        .checked_add(Duration::from_secs(3600))
        .ok_or(Failure::Deadline)?;
    let end: Instant = future.checked_add(WAIT).ok_or(Failure::Deadline)?;
    let mut ahead: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, future);
    let (_, mut premature, _): Schedule<'_> = scheduled(
        &policy.source,
        &policy.expected,
        &controls,
        &ahead,
        future..end,
    )?;
    assert_eq!(
        premature.trigger_series_for_test(&ahead, &policy.authority, refuse_unexpected),
        CadenceTrigger::Early
    );
    assert!(
        !premature
            .status(&ahead)
            .map_err(|_| Failure::Control)?
            .claimed
    );
    ahead.withdraw();
    assert_eq!(
        premature.trigger_series_for_test(&ahead, &policy.authority, refuse_unexpected),
        CadenceTrigger::FrameUnavailable
    );
    clock.advance_to(cutoff).map_err(|_| Failure::Control)?;
    assert_eq!(
        driver.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::Claimed
    );
    assert!(matches!(
        driver.round_outcome(),
        Some(CadenceRoundOutcome::CutoffElapsed)
    ));
    assert_eq!(
        driver.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::AlreadyClaimed
    );
    check_protected_edges(policy, &controls)?;
    check_schedule_policy(&mut fixture, &controls, &clock, cutoff)
}

/// Challenge valid controls and identities paired with the wrong driver.
/// # Errors
/// Preserve save, binding and original history readback failures.
/// # Panics
/// Reject a silently ignored timer, another source or a charged stale request.
fn check_schedule_policy(
    fixture: &mut Fixture,
    controls: &crate::ControlSchedule,
    clock: &ControlledCadenceClock,
    cutoff: Instant,
) -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    let policy: &mut LoopbackSource = &mut fixture.installed;
    let window: Range<Instant> = cutoff..fixture.mapping_end;
    for (stop, invalidate) in [(Some(WAIT), None), (None, Some(Duration::ZERO))] {
        let timers: crate::ControlSchedule =
            crate::ControlSchedule::new(stop, invalidate).map_err(|_| Failure::Control)?;
        let (_, mut timed, _): Schedule<'_> = scheduled(
            &policy.source,
            &policy.expected,
            &timers,
            clock,
            window.clone(),
        )?;
        assert_eq!(
            timed.trigger_series_for_test(clock, &policy.authority, refuse_unexpected),
            CadenceTrigger::Claimed
        );
        assert!(matches!(
            timed.round_outcome(),
            Some(CadenceRoundOutcome::IncompatibleTimers)
        ));
    }
    let foreign: Fixture = Fixture::new()?;
    for handle in [&policy.alias, &foreign.installed.source] {
        let (_, mut crossed, _): Schedule<'_> =
            scheduled(handle, &policy.expected, controls, clock, window.clone())?;
        assert_eq!(
            crossed.trigger_series_for_test(clock, &policy.authority, refuse_unexpected),
            CadenceTrigger::Claimed
        );
        assert!(matches!(
            crossed.round_outcome(),
            Some(CadenceRoundOutcome::SourceRefused(
                SourcePolicyError::ConfigurationChanged
            ))
        ));
    }
    let (_, mut stale, _): Schedule<'_> =
        scheduled(&policy.source, &policy.expected, controls, clock, window)?;
    let _changed: crate::SourceConfigurationSnapshot = policy
        .authority
        .replace_source_scale(&policy.expected, SourceScale::Smeared)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(
        stale.trigger_series_for_test(clock, &policy.authority, |owner, expected, limit| {
            refuse_submission(owner, AcquisitionTarget::Direct(expected), limit, &SLOT)
        }),
        CadenceTrigger::Claimed
    );
    let Some(CadenceRoundOutcome::ProtectedSeries(result)) = stale.round_outcome() else {
        return Err(Failure::Control);
    };
    assert_eq!(
        result
            .as_ref()
            .as_ref()
            .err()
            .and_then(SourceProtectedProbeFailure::source_policy_error),
        Some(SourcePolicyError::ConfigurationChanged)
    );
    let history: MutexGuard<'_, SourceHistory> = policy
        .authority
        .history_slot(&policy.expected)
        .map_err(Failure::SourcePolicy)?;
    assert!(!history.latest_attempt(&policy.expected, NonZeroU64::MIN));
    assert!(history.committed().is_none());
    Ok(())
}

/// Exercise each independent release condition on a fresh controlled frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RetirementTrial {
    /// Registration failed without proving absence of a native registration.
    Registration,
    /// The worker has not been collected even when Stop succeeded.
    Collection,
    /// The worker did not start and the real observer close reports an error.
    Close,
    /// No result returns to the frame owner.
    Unwind,
    /// The worker retired normally but its operation failed.
    Retired,
}

/// An injected collection refusal, explicit close failure and unwind
/// keep the frame across issuer replacement. A retired failure releases it.
/// # Errors
/// Preserve failed scheduling, configuration and receipt setup.
/// # Panics
/// Detect a second operation or lost worker and cleanup diagnostics.
#[test]
fn cadence_fences_series_on_retirement_loss() -> Result<(), Failure> {
    use crate::nts_ke_experiment::RunFailed;
    use RetirementTrial::{Close, Collection, Registration, Retired, Unwind};
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

    static SLOT: WorkerSlot = WorkerSlot::new();
    static REGISTRATION: WorkerSlot = WorkerSlot::new();
    let fixture: Fixture = Fixture::new()?;
    let policy: &LoopbackSource = &fixture.installed;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    for fault in [Collection, Close, Unwind, Retired, Registration] {
        let due: Instant = Instant::now();
        let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, due);
        let (_, mut driver, _): Schedule<'_> = scheduled(
            &policy.source,
            &policy.expected,
            &controls,
            &clock,
            due..fixture.mapping_end,
        )?;
        let returned: std::thread::Result<CadenceTrigger> = catch_unwind(AssertUnwindSafe(|| {
            driver.trigger_series_for_test(&clock, &policy.authority, |owner, expected, limit| {
                let cause: RunFailed = match fault {
                    Registration => {
                        return owner.invoke_series_for_test(
                            (AcquisitionTarget::Direct(expected), None),
                            limit,
                            &REGISTRATION,
                            |_| Err::<fn() -> Result<(), std::num::NonZeroU32>, ()>(()),
                            |_, _| Err(crate::nts_ke_experiment::job::SubmitError::Control),
                            crate::nts_ke_experiment::unmodified_receiving,
                        );
                    }
                    Collection => RunFailed::Collection(CollectError::Control),
                    Close => {
                        return refuse_submission(
                            owner,
                            AcquisitionTarget::Direct(expected),
                            limit,
                            &SLOT,
                        );
                    }
                    Unwind => resume_unwind(Box::new(())),
                    Retired => RunFailed::Operation(Failure::Deadline.into()),
                };
                Err(SourceProtectedProbeFailure::from_run_failure(cause))
            })
        }));
        if fault == Unwind {
            assert!(returned.is_err_and(|payload| payload.is::<()>()));
            assert!(driver.take_round_receipt().is_none());
        } else {
            assert_eq!(
                returned.map_err(|_| Failure::Control)?,
                CadenceTrigger::Claimed
            );
            let Some(CadenceRoundOutcome::ProtectedSeries(result)) = driver.round_outcome() else {
                return Err(Failure::Control);
            };
            let failure: &SourceProtectedProbeFailure =
                result.as_ref().as_ref().err().ok_or(Failure::Control)?;
            assert_eq!(
                failure.power_unregistration_error(),
                (fault == Close).then_some(std::num::NonZeroU32::MIN)
            );
            assert!(!failure.power_stop_failed());
            if fault == Registration {
                assert!(matches!(
                    failure.run_failure(),
                    RunFailed::PowerRegistration
                ));
            }
        }
        drop(driver);
        let (_, mut next, _): Schedule<'_> = scheduled(
            &policy.source,
            &policy.expected,
            &controls,
            &clock,
            due..fixture.mapping_end,
        )?;
        assert_eq!(
            next.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
            if fault == Retired {
                CadenceTrigger::Claimed
            } else {
                CadenceTrigger::RoundInFlight
            },
            "{fault:?}"
        );
        if fault != Retired {
            let plain: crate::AddressRoundConfig =
                crate::AddressRoundConfig::new(&[fixture.remote], WAIT, WAIT)
                    .map_err(|_| Failure::Control)?;
            assert_eq!(next.trigger(&clock, plain), CadenceTrigger::RoundInFlight);
        }
    }
    committed_before_failed_close()
}

/// A failed observer close does not erase an already committed fit. It
/// still prevents any further work through the same frame.
/// # Errors
/// Preserve peer, installation and receipt failures.
/// # Panics
/// Reject lost diagnostics or reusable capacity on the successful report path.
fn committed_before_failed_close() -> Result<(), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static ADMISSION: ProcessAdmission = ProcessAdmission::new();
    let fixture: Fixture = Fixture::new()?;
    let policy: &LoopbackSource = &fixture.installed;
    let controls: crate::ControlSchedule =
        crate::ControlSchedule::new(None, None).map_err(|_| Failure::Control)?;
    let now: Instant = Instant::now();
    let clock: ControlledCadenceClock = ControlledCadenceClock::new(NonZeroU64::MIN, now);
    let window: Range<Instant> = now..fixture.mapping_end;
    let (_, mut driver, _): Schedule<'_> = scheduled(
        &policy.source,
        &policy.expected,
        &controls,
        &clock,
        window.clone(),
    )?;
    let error: Option<std::num::NonZeroU32> = Some(std::num::NonZeroU32::MIN);
    let seen: [LoopbackPeerLeg<Instant>; 3] = scheduled_fit(
        &fixture,
        &mut driver,
        &clock,
        window.clone(),
        (&SLOT, &ADMISSION),
        error,
    )?;
    let receipt: CadenceRoundReceipt = driver.take_round_receipt().ok_or(Failure::Control)?;
    assert!(driver.take_round_receipt().is_none());
    drop(driver);
    let CadenceRoundOutcome::ProtectedSeries(result) = receipt.into_outcome() else {
        return Err(Failure::Control);
    };
    let report: crate::ManagedProtectedSeriesReport = (*result).map_err(|_| Failure::Control)?;
    check_udp_series(&report, &seen, true, error)?;
    assert!(report.evidence().is_some());
    let (_, mut next, _): Schedule<'_> =
        scheduled(&policy.source, &policy.expected, &controls, &clock, window)?;
    assert_eq!(
        next.trigger_series_for_test(&clock, &policy.authority, refuse_unexpected),
        CadenceTrigger::RoundInFlight
    );
    Ok(())
}

/// Submit the actual managed command to one controlled provider.
/// The healthy UDP peer stays bound until the worker and observer have retired.
/// # Errors
/// Preserve acquisition, peer, receiver and output failures.
/// # Panics
/// Require one original request and the exact unmapped disposition with no Core row.
fn ordinary_probe(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    close: Result<(), std::num::NonZeroU32>,
    resume: bool,
) -> Result<(ExitCode, Vec<u8>), Failure> {
    let (socket, remote): (UdpSocket, SocketAddr) = bind_managed_loopback_peer()?;
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    let provider: Arc<OnceLock<Weak<()>>> = Arc::new(OnceLock::new());
    let mut args: std::iter::Peekable<std::array::IntoIter<OsString, 4>> =
        probe_arguments(&remote.to_string()).into_iter().peekable();
    let (result, seen): ProbeExchange =
        std::thread::scope(|scope| -> Result<ProbeExchange, Failure> {
            let peer: std::thread::ScopedJoinHandle<'_, Result<LoopbackPeerLeg<Instant>, Failure>> =
                std::thread::Builder::new()
                    .spawn_scoped(scope, || {
                        serve_initial(
                            &socket,
                            LoopbackSuccessor::ApplyOrdinary.first_reply(),
                            || Ok(Instant::now()),
                        )
                    })
                    .map_err(|_| Failure::Control)?;
            let result: ProbeOutcome = selected_probe(
                &mut args,
                crate::source_policy::isolated_authority,
                |authority, expected, plan| {
                    assert_eq!(plan, ManagedProtectedPlan::OneAuthenticatedExchange);
                    assert_probe_target(authority, expected, remote);
                    let outcome: ProbeOutcome = authority.invoke_plan_with(
                        (expected, None, Some(cutoff), plan),
                        ManagedWorker::new(slot),
                        |target| {
                            if resume {
                                target.schedule_receiving_resume().map_err(|_| ())?;
                            }
                            Ok(|| {
                                assert_eq!(provider.get().map(Weak::strong_count), Some(0));
                                close
                            })
                        },
                        |reservation, requests| {
                            super::submit_selected_loopback(
                                (reservation, requests),
                                admission,
                                Arc::clone(&provider),
                                cutoff,
                                (remote, None),
                                Hooks::none(),
                            )
                        },
                        |context, joined| {
                            assert_eq!(provider.get().map(Weak::strong_count), Some(1));
                            single_capture(context, joined, None)
                        },
                        #[cfg(windows)]
                        None,
                    );
                    assert!(
                        authority
                            .history_slot(expected)
                            .is_ok_and(|owner| owner.committed().is_none())
                    );
                    outcome
                },
            )
            .ok_or(Failure::Control)?;
            Ok((result, peer.join().map_err(|_| Failure::Control)??))
        })?;
    let report: &ManagedProtectedReport = result.as_ref().map_err(|_| Failure::Control)?;
    let (power, label): (ManagedPowerObservation, &str) = if resume {
        (ManagedPowerObservation::Invalidated, "invalidated")
    } else {
        (ManagedPowerObservation::NoEventObserved, "no-event")
    };
    assert_single_job(
        report,
        seen,
        ProtectedReceiptAdmission::MappingUnavailable,
        power,
        156,
    )?;
    assert_eq!(provider.get().map(Weak::strong_count), Some(0));
    socket.set_nonblocking(true).map_err(|_| Failure::Control)?;
    assert!(
        socket
            .recv_from(&mut [0; 1])
            .is_err_and(|error| error.kind() == std::io::ErrorKind::WouldBlock)
    );
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: ExitCode =
        output::write_managed(&result, &mut stdout, &mut stderr).map_err(|_| Failure::Control)?;
    assert_eq!(report.power_unregistration_error(), close.err());
    assert_eq!(
        stdout,
        format!("scope=engine-ke-managed-utc eligible=0 fresh_sync=0 outcome=ordinary cause=mapping-unavailable authenticated=1 history_rows=0 attempted_sends=1 fully_submitted_sends=1 li=0 warning=absent day_end=absent exchange=absent power={label} native_cleanup_qualified=0\n").as_bytes()
    );
    Ok((code, stderr))
}

/// The controlled KE selects port 123. A different command pin must stop
/// before exchange. A matching pin receives an authenticated DENY.
/// # Errors
/// Refuse missing selection, worker failure or deadline overflow.
/// # Panics
/// Check actual exchange count, absence of Core writes and source restriction.
fn probe_control(
    slot: &'static WorkerSlot,
    admission: &'static ProcessAdmission,
    matches_port: bool,
) -> Result<ManagedProtectedReport, Failure> {
    let remote: SocketAddr =
        SocketAddr::from(([127, 0, 0, 1], if matches_port { 123 } else { 124 }));
    let mut args: std::iter::Peekable<std::array::IntoIter<OsString, 4>> =
        probe_arguments(&remote.to_string()).into_iter().peekable();
    let cutoff: Instant = Instant::now().checked_add(WAIT).ok_or(Failure::Deadline)?;
    selected_probe(
        &mut args,
        crate::source_policy::isolated_authority,
        |authority, expected, plan| {
            let result: ProbeOutcome = authority.invoke_plan_with(
                (expected, None, Some(cutoff), plan),
                ManagedWorker::new(slot),
                |_| Ok(|| Err(std::num::NonZeroU32::MIN)),
                |reservation, requests| {
                    reservation.submit_selected_fixture(
                        requests,
                        admission,
                        super::component_provider,
                        move |config, provider, control, writer| {
                            let mut producer: super::ScriptProducer<'_> =
                                super::ScriptProducer::new(
                                    config,
                                    provider,
                                    vec![Ok(())],
                                    super::ExchangeCase::Healthy,
                                );
                            producer.managed_initial_control =
                                Some(super::ProtectedControlKind::Deny);
                            let outcome: crate::nts_ke_experiment::job::Operation =
                                super::drive_successor_fixture(
                                    config,
                                    provider,
                                    control,
                                    &mut producer,
                                    writer,
                                );
                            assert_eq!(
                                (producer.establish_calls, producer.exchange_calls),
                                (1, usize::from(matches_port))
                            );
                            outcome
                        },
                        Hooks::none(),
                    )
                },
                |context, _| context,
                #[cfg(windows)]
                None,
            );
            assert!(
                authority
                    .history_slot(expected)
                    .is_ok_and(|owner| owner.committed().is_none())
            );
            if matches_port {
                assert!(
                    authority
                        .source(0)
                        .and_then(|source| source.policy_snapshot(remote))
                        .is_ok_and(
                            |snapshot| snapshot.source().refused() && snapshot.endpoint().refused()
                        )
                );
            }
            result
        },
    )
    .ok_or(Failure::Control)?
    .map_err(|_| Failure::Control)
}

/// Keep control, port refusal, independent observer failure and sink loss distinct.
/// # Errors
/// Preserve original worker and encoding failures.
/// # Panics
/// Verify exact typed outcomes, work and no secondary write after a failed sink.
#[test]
fn probe_preserves_control_and_sink_failures() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    for (i, matching) in [false, true].into_iter().enumerate() {
        let report: ManagedProtectedReport = probe_control(&SLOTS[i], &CLAIMS[i], matching)?;
        assert_eq!(
            (report.attempted_sends(), report.fully_submitted_sends()),
            (usize::from(matching), usize::from(matching))
        );
        assert!(report.evidence().is_none());
        let expected: &str = if matching {
            assert!(
                matches!(report.terminal(),ManagedProtectedTerminal::Restriction(control) if control.code()=="DENY" && control.authenticated())
            );
            "outcome=restriction cause=DENY authenticated=1 history_rows=0 attempted_sends=1 fully_submitted_sends=1"
        } else {
            assert!(
                matches!(report.terminal(),ManagedProtectedTerminal::Refused(error) if error.labels()==("source-policy","refused"))
            );
            "outcome=refused cause=operation authenticated=unknown history_rows=0 attempted_sends=0 fully_submitted_sends=0"
        };
        let outcome: ProbeOutcome = Ok(report);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let mut short: [u8; 4] = [0; 4];
        let error: std::io::Error =
            output::write_managed(&outcome, &mut short.as_mut_slice(), &mut stderr)
                .err()
                .ok_or(Failure::Control)?;
        assert_eq!(error.kind(), std::io::ErrorKind::WriteZero);
        assert_eq!(&short, b"scop");
        assert_eq!(stderr, b"");
        let code: ExitCode = output::write_managed(&outcome, &mut stdout, &mut stderr)
            .map_err(|_| Failure::Control)?;
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(
            stdout,
            format!("scope=engine-ke-managed-utc eligible=0 fresh_sync=0 {expected} power=no-event native_cleanup_qualified=0\n").as_bytes()
        );
        let refusal: &str = if matching {
            ""
        } else {
            "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=source-policy cause=refused cleanup_stage=none cleanup_cause=none admission_stage=none admission_cause=none\n"
        };
        let cleanup: &str = "scope=engine-ke-prototype eligible=0 fresh_sync=0 stage=power-cleanup stop_failed=0 unregistration_failed=1\n";
        assert_eq!(stderr, format!("{refusal}{cleanup}").as_bytes());
    }
    Ok(())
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
    static SLOTS: [WorkerSlot; 6] = [const { WorkerSlot::new() }; 6];
    static ADMISSIONS: [ProcessAdmission; 6] = [const { ProcessAdmission::new() }; 6];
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
    let disruptions: [(LateAction, ProtectedReceiptAdmission); 4] = [
        (
            LateAction::TransposeFrames,
            ProtectedReceiptAdmission::ForeignMapping,
        ),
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
        &SLOTS[5],
        &ADMISSIONS[5],
        &Trial::new(Some(&mapping), ProtectedReceiptAdmission::HistoryCommitted),
    )?;
    let fresh: Snapshot = fresh.ok_or(Failure::Control)?;
    let fresh_origin: Instant =
        assert_commit(&fixture, &fresh, &report, &times, 6, INITIAL_REVISION)?;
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
                        AcquisitionTarget::Direct(&installed.expected),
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
            let _: [LoopbackPeerLeg<Instant>; 2] = peer.join().map_err(|_| Failure::Control)??;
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
