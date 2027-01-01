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

use time_core::leap::LeapContext;
use time_core::{
    DeclaredObservationContext, ExactObservationRow, FixtureConditionedSource, FixtureContributor,
    FixtureProjectionTerms,
};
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
use crate::nts_ke_experiment::datagram::tests::{LoopbackPeerLeg, serve_initial};
use crate::nts_ke_experiment::datagram::{ManagedProtectedHistory, ReceivedInvocation};
use crate::nts_ke_experiment::job::{
    CollectError, Hooks, ManagedWorker, Observation, ProtectedRequests, ReceivingOutcome,
    SubmittedJob, Termination, WorkerSlot,
};
use crate::nts_ke_experiment::managed_preview::selected_probe;
use crate::nts_ke_experiment::power_target::{
    ActivePower, ManagedPowerObservation, PowerEvent, PowerTarget,
};
use crate::nts_ke_experiment::receiving::{
    FixtureNativeCapture, HistoryClock, HistoryDeclaration, HistoryMapping, HistoryMappingLease,
    HistoryMappingOwner, ManagedReceivingContext, MappingBounds, SourceAttempt, SourceHistory,
};
use crate::nts_ke_experiment::{
    Config, Failure, InvocationCompletion, ManagedObservedJob, ManagedSuccessorEffect,
    ObservedInvocation, ProcessAdmission, StopDisposition, finish_observing, output,
    prepare_managed_observed, receive_managed_joined,
};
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
    let span: EraWindow = EraWindow::new(protection_start, (6_000_000_121_i128 << 32) - 1)
        .map_err(|_| Failure::Control)?;
    let protection: LeapDateScope = LeapDateScope::new(span).map_err(|_| Failure::Control)?;
    let context: LeapContext<'static> =
        LeapContext::new(calendar, exchange.dates(), protection).map_err(|_| Failure::Control)?;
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

/// Exercise the normal owned facade and one real loopback request. Only the
/// submitted plan can be crossed for the refusal control.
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
    let (outcome, seen): (
        Result<ManagedProtectedReport, SourceProtectedProbeFailure>,
        LoopbackPeerLeg<Instant>,
    ) = std::thread::scope(|scope| -> Result<_, Failure> {
        let peer = std::thread::Builder::new()
            .spawn_scoped(scope, || {
                serve_initial(&fixture.socket, reply, || Ok(Instant::now()))
            })
            .map_err(|_| Failure::Control)?;
        let outcome = fixture.installed.authority.invoke_plan_with(
            (&fixture.installed.expected, mapping, Some(cutoff), plan),
            worker.worker,
            |_| Ok(|| Ok(())),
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
                    Arc::clone(worker.provider),
                    cutoff,
                    fixture.remote,
                    Hooks::none(),
                )
            },
            |context, joined| single_capture(context, joined, close),
            #[cfg(windows)]
            None,
        );
        Ok((outcome, peer.join().map_err(|_| Failure::Control)??))
    })?;
    assert_eq!(worker.provider.get().map(Weak::strong_count), Some(1));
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
fn probe_arguments(udp: &str) -> [OsString; 4] {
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
#[test]
fn probe_rejects_invalid_inputs_before_installation() -> Result<(), Failure> {
    let reject = |args: Vec<OsString>, expected: Option<(&str, &str)>| -> Result<(), Failure> {
        let mut values: std::iter::Peekable<std::vec::IntoIter<OsString>> =
            args.clone().into_iter().peekable();
        let installed: std::cell::Cell<bool> = std::cell::Cell::new(false);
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
            assert!(result.is_none() && values.eq(args));
            return Ok(());
        };
        let outcome: ProbeOutcome = result.ok_or(Failure::Control)?;
        let error: &SourceProtectedProbeFailure = outcome.as_ref().err().ok_or(Failure::Control)?;
        assert_eq!(error.labels(), labels);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let code: ExitCode = output::write_managed(&outcome, &mut stdout, &mut stderr)
            .map_err(|_| Failure::Control)?;
        assert_eq!(
            code,
            if labels.1 == "arguments" {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            }
        );
        assert!(stdout.is_empty() && !stderr.is_empty() && stderr.len() <= 384);
        assert!(
            !stderr
                .windows(4)
                .any(|chunk| chunk == b"127." || chunk == b"Time")
        );
        Ok(())
    };
    let valid: Vec<OsString> = probe_arguments("127.0.0.1:123").into();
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
                    assert_eq!(expected.declared_scale(), SourceScale::UnsmearedUtc);
                    assert_eq!(expected.addresses().len(), 1);
                    assert!(expected.addresses().allows(remote));
                    assert!(
                        authority
                            .authorize_protected_ke(expected)
                            .is_ok_and(|selected| {
                                let target: &crate::KePreviewTarget =
                                    selected.definition().target();
                                target.identity() == "Time.Example"
                                    && target.peer().port() == 4460
                                    && target.peer().ip() == remote.ip()
                            })
                    );
                    let outcome: ProbeOutcome = authority.invoke_plan_with(
                        (expected, None, Some(cutoff), plan),
                        ManagedWorker::new(slot),
                        |target| {
                            if resume {
                                target.schedule_receiving_resume().map_err(|_| ())?;
                            }
                            Ok(move || close)
                        },
                        |reservation, requests| {
                            super::submit_selected_loopback(
                                (reservation, requests),
                                admission,
                                Arc::clone(&provider),
                                cutoff,
                                remote,
                                Hooks::none(),
                            )
                        },
                        |context, joined| single_capture(context, joined, None),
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
