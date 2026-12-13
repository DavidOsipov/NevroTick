// SPDX-License-Identifier: GPL-2.0-only
//! Three planned same-peer acquisitions with private, consume-once receiving state.
//!
//! One actual execution origin is retained across three distinct request/socket
//! owners. Transport completion and nominal arithmetic are historical evidence;
//! physical admission, statistical samples, authentication and eligibility remain
//! unavailable. The original two-peer pilot is not rearmed or repeatedly invoked.

use std::{
    fmt,
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
    time::{Duration, Instant},
};

use garde::Validate;
use tokio::{
    sync::watch,
    time::{Instant as TokioInstant, Sleep, sleep_until},
};

use super::source_policy::observations::InstantRead;
use super::{
    ApplicationClockCapture, Control, ControlHandle, ControlSchedule, ExperimentalProfile,
    FailureSummary, IoCause, IoOutcome, LiveSlot, MAX_TIMEOUT, NativeDatagramPlatform,
    NativeReadOutcome, PACKET_BYTES, PilotError, RECEIVE_BYTES, ReadDatagram, Rejection,
    ReplyCommit, RunClockContext, SlotReport, SourceConfigurationSnapshot, SourceIdentity,
    StagedReply, Status, TerminalOutcome, TimerAction, attempt_send, charge_selected_datagram,
    classify_read_result, finish_timer, latest, observe_retired_reply, prepare_slot,
    refresh_source_policy, stage_observed_reply, start_timer, try_commit_reply,
};
#[cfg(test)]
use super::{SoftwareClock, source_policy::observations::SerialReads};
use ntp_wire::FrameLimits;

#[path = "address_round.rs"]
pub(super) mod address_round;

/// Fixed planned attempts, never a target count of successful measurements.
const ATTEMPTS: usize = 3;
/// Maximum pre-socket retry hints after the first setup attempt, not a poll interval.
const POLICY_SETUP_WAKE_CAP: usize = 64;

/// Raw new configuration fields share one mandatory bounded rule.
#[derive(Validate)]
struct ConfigCandidate {
    /// Endpoint and both lifetimes are admitted together before preparation.
    #[garde(custom(config_rule))]
    values: (SocketAddr, Duration, Duration),
}

/// Classify the complete fixed laboratory configuration without effects.
fn config_issue((peer, request, series): (SocketAddr, Duration, Duration)) -> Option<PilotError> {
    if !super::lab_peer_is_valid(peer) {
        return Some(PilotError::InvalidPeer);
    }
    if request.is_zero() || series.is_zero() || request > series || series > MAX_TIMEOUT {
        return Some(PilotError::InvalidTimeout);
    }
    None
}

/// Adapt the configuration predicate without exposing endpoint or duration data.
/// # Errors
/// Return fixed text for an invalid laboratory configuration.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Garde custom rules require borrowed raw fields and their unit context"
)]
fn config_rule(values: &(SocketAddr, Duration, Duration), (): &()) -> garde::Result {
    if config_issue(*values).is_none() {
        Ok(())
    } else {
        Err(garde::Error::new(
            "invalid acquisition series configuration",
        ))
    }
}

/// Checked immutable plan for exactly three sequential attempts to one peer.
///
/// No source identity, production generation, quality or eligibility is asserted.
/// Raw construction and mutation cannot bypass admission:
/// ```compile_fail,E0451
/// use nevrotick_engine::SeriesConfig;
/// fn bypass(base: SeriesConfig) {
///     let _ = SeriesConfig { request_timeout: std::time::Duration::ZERO, ..base };
/// }
/// ```
/// ```compile_fail,E0616
/// use nevrotick_engine::SeriesConfig;
/// fn mutate(mut plan: SeriesConfig) { plan.series_timeout = std::time::Duration::ZERO; }
/// ```
/// ```compile_fail,E0599
/// use nevrotick_engine::SeriesConfig;
/// let _ = SeriesConfig::default();
/// ```
pub struct SeriesConfig {
    /// One explicitly configured, checked loopback endpoint.
    peer: SocketAddr,
    /// Positive per-request lifetime, no greater than the series lifetime.
    request_timeout: Duration,
    /// Positive total lifetime, at most the existing thirty-second lab ceiling.
    series_timeout: Duration,
    /// Optional already-checked experimental declaration; not physical evidence.
    profile: Option<ExperimentalProfile>,
}

impl SeriesConfig {
    /// Copy the actual checked destination without introducing a new configuration source.
    pub(super) const fn peer(&self) -> SocketAddr {
        self.peer
    }
    /// Admit endpoint and lifetimes through the sole mandatory Garde path.
    /// # Errors
    /// Reject endpoint first, then zero, inverted or oversized lifetimes.
    ///
    /// ```
    /// use std::{net::SocketAddr, time::Duration};
    /// use nevrotick_engine::SeriesConfig;
    /// let peer = SocketAddr::from(([127, 0, 0, 1], 41001));
    /// assert!(SeriesConfig::new(peer, Duration::from_millis(100), Duration::from_secs(1)).is_ok());
    /// assert!(SeriesConfig::new(peer, Duration::ZERO, Duration::from_secs(1)).is_err());
    /// ```
    pub fn new(
        peer: SocketAddr,
        request_timeout: Duration,
        series_timeout: Duration,
    ) -> Result<Self, PilotError> {
        let candidate = ConfigCandidate {
            values: (peer, request_timeout, series_timeout),
        };
        candidate
            .validate()
            .map_err(|_| config_issue(candidate.values).unwrap_or(PilotError::InternalState))?;
        Ok(Self {
            peer,
            request_timeout,
            series_timeout,
            profile: None,
        })
    }

    /// Attach an immutable checked declaration without granting physical admission.
    #[must_use]
    pub fn with_experimental_profile(mut self, profile: ExperimentalProfile) -> Self {
        self.profile = Some(profile);
        self
    }

    /// Borrow-free copy of the original one-run declaration for its session owner.
    /// This supplies no mapping authority or model spanning separate executions.
    #[must_use]
    pub(super) const fn experimental_profile(&self) -> Option<ExperimentalProfile> {
        self.profile
    }
}

impl fmt::Debug for SeriesConfig {
    /// Redact endpoint, durations and the experimental declaration.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SeriesConfig { .. }")
    }
}

/// Fixed entropy-derived tokens are admitted together before any socket exists.
#[derive(Validate)]
struct TokenCandidate {
    /// Three nonzero, pairwise distinct opaque request tokens.
    #[garde(custom(token_rule))]
    tokens: [[u8; 8]; ATTEMPTS],
}

/// Classify fixed token bytes without formatting, retries or external effects.
fn token_issue(tokens: &[[u8; 8]; ATTEMPTS]) -> Option<PilotError> {
    if tokens.contains(&[0; 8]) {
        Some(PilotError::ZeroToken)
    } else if tokens[0] == tokens[1] || tokens[0] == tokens[2] || tokens[1] == tokens[2] {
        Some(PilotError::DuplicateToken)
    } else {
        None
    }
}

/// Adapt fixed token admission to Garde without exposing correlation bytes.
/// # Errors
/// Reject zero or repeated tokens with fixed bounded text.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Garde custom rules require borrowed raw fields and their unit context"
)]
fn token_rule(tokens: &[[u8; 8]; ATTEMPTS], (): &()) -> garde::Result {
    if token_issue(tokens).is_none() {
        Ok(())
    } else {
        Err(garde::Error::new("invalid acquisition series tokens"))
    }
}

/// Construct three inert requests from one successfully filled entropy buffer.
/// # Errors
/// Reject zero/duplicate tokens through mandatory validation, without regeneration.
fn series_packets(entropy: &[u8; 24]) -> Result<[[u8; PACKET_BYTES]; ATTEMPTS], PilotError> {
    // The fixed twenty-four-byte input has exactly three complete eight-byte chunks.
    let (tokens, _) = entropy.as_chunks::<8>();
    let candidate = TokenCandidate {
        tokens: tokens.try_into().map_err(|_| PilotError::InternalState)?,
    };
    candidate
        .validate()
        .map_err(|_| token_issue(&candidate.tokens).unwrap_or(PilotError::InternalState))?;
    let mut packets = [[0; PACKET_BYTES]; ATTEMPTS];
    for (packet, token) in packets.iter_mut().zip(candidate.tokens) {
        packet[0] = 0x23;
        packet[40..48].copy_from_slice(&token);
    }
    Ok(packets)
}

/// Opaque entropy/control preparation; no socket, runtime or queue is created.
///
/// Preparation is consumed exactly once:
/// ```compile_fail,E0382
/// use nevrotick_engine::{PreparedSeries, ControlSchedule, execute_series};
/// fn reuse(plan: PreparedSeries, first: ControlSchedule, second: ControlSchedule) {
///     let _ = execute_series(plan, &first);
///     let _ = execute_series(plan, &second);
/// }
/// ```
/// ```compile_fail,E0451
/// use nevrotick_engine::PreparedSeries;
/// fn bypass(base: PreparedSeries, peer: std::net::SocketAddr) { let _ = PreparedSeries { peer, ..base }; }
/// ```
pub struct PreparedSeries {
    /// Actual retained source ownership for every request in this prepared series.
    source_policy: super::source_policy::SourceMode,
    /// Immutable endpoint admitted by the actual configuration constructor.
    peer: SocketAddr,
    /// Admitted per-request lifetime.
    request_timeout: Duration,
    /// Admitted total lifetime.
    series_timeout: Duration,
    /// Retained optional declaration, unchanged for all requests.
    profile: Option<ExperimentalProfile>,
    /// Exactly three distinct inert requests; never published or logged.
    packets: [[u8; PACKET_BYTES]; ATTEMPTS],
    /// The unique series owner's current control stream.
    control: watch::Receiver<Control>,
    /// Internal sender makes external-handle drop harmless.
    control_handle: ControlHandle,
    /// Invocation-local notification selected by private causal controls only.
    #[cfg(test)]
    test_final_guard_observer: Option<Arc<FinalGuardCallback>>,
    /// Substitute only the final observation on this specific private test plan.
    #[cfg(test)]
    pub(super) test_done_clock: Option<fn(&SeriesReport) -> Instant>,
}

/// Invocation-local observation, without mutable access to the plan or driver.
#[cfg(test)]
type FinalGuardCallback = dyn Fn(TestFinalGuardEvent, &ControlHandle) + Send + Sync;

/// Notification points outside the final watch guard of an actual request.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(super) enum TestFinalGuardEvent {
    /// A genuine staged reply is about to enter its final control guard.
    ReplyBefore,
    /// The final reply guard has completed and dropped its watch borrow.
    ReplyAfter,
    /// Actual writable readiness is about to enter its final send guard.
    WritableBefore,
    /// The concrete send guard has completed and dropped its watch borrow.
    WritableAfter,
}

/// Notification bound internally to the prepared invocation's actual control owner.
#[cfg(test)]
#[derive(Clone)]
pub(super) struct TestFinalGuardObserver {
    /// The callback may retain an independent test input, such as the caller's cutoff.
    callback: Arc<FinalGuardCallback>,
    /// The exact sender owned by this prepared series, never a caller label.
    handle: ControlHandle,
}

#[cfg(test)]
impl TestFinalGuardObserver {
    /// Bind the test notification to the exact plan's existing control owner.
    fn from_prepared(prepared: &PreparedSeries) -> Option<Self> {
        prepared
            .test_final_guard_observer
            .as_ref()
            .map(|callback| Self {
                callback: Arc::clone(callback),
                handle: prepared.control_handle.clone(),
            })
    }

    /// Notify a private causal control only after releasing protected custody.
    fn observe(&self, event: TestFinalGuardEvent) {
        (self.callback)(event, &self.handle);
    }
}

/// Select a notification on this actual plan without accepting another control owner.
#[cfg(test)]
pub(super) fn set_test_final_guard_observer(
    prepared: &mut PreparedSeries,
    observer: impl Fn(TestFinalGuardEvent, &ControlHandle) + Send + Sync + 'static,
) {
    prepared.test_final_guard_observer = Some(Arc::new(observer));
}

/// Observe the original slot's final guards in the private address-round controls.
#[cfg(test)]
pub(super) fn observe_slot_final_guards(
    slot: &mut LiveSlot,
    handle: &ControlHandle,
    observer: impl Fn(TestFinalGuardEvent, &ControlHandle) + Send + Sync + 'static,
) {
    slot.test_final_guard_observer = Some(TestFinalGuardObserver {
        callback: Arc::new(observer),
        handle: handle.clone(),
    });
}

impl fmt::Debug for PreparedSeries {
    /// Redact packets, controls and configured payloads.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PreparedSeries { .. }")
    }
}

/// Read exactly twenty-four entropy bytes once and retain three checked requests.
///
/// Creates no socket/runtime; successful preparation owns one bounded watch value.
/// # Errors
/// Reject an entered runtime before entropy, then entropy or token admission.
pub fn prepare_series(
    config: &SeriesConfig,
) -> Result<(PreparedSeries, ControlHandle), PilotError> {
    prepare_series_with_entropy(config, |entropy| {
        getrandom::fill(entropy).map_err(|_| PilotError::Entropy)
    })
}

/// Preserve the owning session's closed policy mode through the same entropy kernel.
/// # Errors
/// Reject an entered runtime before entropy, then entropy or checked-token failure.
pub(super) fn prepare_series_for_source(
    config: &SeriesConfig,
    source_policy: super::source_policy::SourceMode,
) -> Result<(PreparedSeries, ControlHandle), PilotError> {
    prepare_series_with_policy(config, source_policy, |entropy| {
        getrandom::fill(entropy).map_err(|_| PilotError::Entropy)
    })
}

/// Invoke exactly one entropy operation after rejecting an entered runtime.
/// The private seam changes no public provider or retry policy; production uses
/// the single original getrandom fill, and fault controls establish propagation only.
/// # Errors
/// Preserve entered-runtime, entropy or subsequent mandatory token refusal.
fn prepare_series_with_entropy(
    config: &SeriesConfig,
    fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
) -> Result<(PreparedSeries, ControlHandle), PilotError> {
    prepare_series_with_policy(config, super::source_policy::SourceMode::UnmanagedLab, fill)
}

/// One preparation kernel retains ownership and invokes its entropy operation exactly once.
/// # Errors
/// Preserve entered-runtime, entropy-provider or mandatory packet/token refusal.
fn prepare_series_with_policy(
    config: &SeriesConfig,
    source_policy: super::source_policy::SourceMode,
    fill: impl FnOnce(&mut [u8; 24]) -> Result<(), PilotError>,
) -> Result<(PreparedSeries, ControlHandle), PilotError> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(PilotError::EnteredRuntime);
    }
    let mut entropy = [0; 24];
    fill(&mut entropy)?;
    let packets = series_packets(&entropy)?;
    let (sender, control) = watch::channel(Control {
        stop: false,
        epoch: 0,
    });
    let control_handle = ControlHandle { sender };
    Ok((
        PreparedSeries {
            source_policy,
            peer: config.peer,
            request_timeout: config.request_timeout,
            series_timeout: config.series_timeout,
            profile: config.profile,
            packets,
            control,
            control_handle: control_handle.clone(),
            #[cfg(test)]
            test_final_guard_observer: None,
            #[cfg(test)]
            test_done_clock: None,
        },
        control_handle,
    ))
}

/// Closed reason a remaining planned request was never started.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeriesNotStartedCause {
    /// The owner observed a latched stop.
    Stopped,
    /// The owner observed an invalidated laboratory epoch.
    Stale,
    /// The original whole-series deadline was reached.
    SeriesDeadline,
    /// Setup or an internal invariant failed; the report retains its primary cause.
    PrimaryFailure,
}

/// Whole-series result, distinct from retained historical request facts.
///
/// Post-transfer control/time decisions are sampled under a short watch read
/// guard. Updates serialized after the final checkpoint do not revise its selected
/// summary or retained terminal records. Primary and cleanup failures remain
/// independently reportable and may select `Failure`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeriesEnd {
    /// All three positions transferred; the final checkpoint observed active
    /// control before the original total deadline. Transport results remain
    /// independent and may include timeouts or numerical refusals.
    Completed,
    /// The owner observed stop, retiring unfinished work and suppressing later sends.
    Stopped,
    /// The owner observed invalidation, preserving earlier terminal records.
    Stale,
    /// The owner observed the original total deadline at a series checkpoint.
    /// This may follow a terminal transfer; every transferred record is retained.
    SeriesDeadline,
    /// Setup, transfer, cleanup or the final chronology check failed.
    Failure,
}

/// Private exclusive state: no issue, an issue without a transferred report, or
/// the actual moved terminal completion.
enum AttemptState {
    /// No request was registered at this position.
    NotStarted(SeriesNotStartedCause),
    /// The socket was registered, but chronology or terminal transfer failed.
    /// This record alone supplies no native send or completion evidence.
    IssuedUnreported {
        /// Original successful Tokio socket registration, on this process clock.
        registered_at: Instant,
    },
    /// Historical terminal record, inseparable from its matching facts.
    Report {
        /// The actual terminal owner result and its bounded cause.
        report: SlotReport,
        /// Original local monotonic event times from the same request owner.
        timing: SeriesAttemptTiming,
    },
}

/// Process-local monotonic history for one registered series request.
///
/// Registration follows successful Tokio socket conversion; terminal time is
/// the first `LiveSlot::finish` transition. Neither instant is a qualified UTC
/// mapping, persistent Q attempt-start time or proof of a native send. The
/// matching `SlotReport` remains the terminal cause owner.
#[derive(Clone, Copy)]
#[must_use = "inspect the retained registration and terminal instants"]
pub struct SeriesAttemptTiming {
    /// Original successful Tokio socket registration.
    registered_at: Instant,
    /// Original first terminal transition of the same live request.
    terminal_at: Instant,
}

impl SeriesAttemptTiming {
    /// Return the original successful socket-registration instant.
    #[must_use]
    pub const fn registered_at(self) -> Instant {
        self.registered_at
    }

    /// Return the first terminal transition, before report transfer or cleanup.
    #[must_use]
    pub const fn terminal_at(self) -> Instant {
        self.terminal_at
    }
}

/// One immutable planned position; it cannot be relabelled or independently filled.
/// ```compile_fail,E0616
/// use nevrotick_engine::SeriesAttempt;
/// fn relabel(mut attempt: SeriesAttempt) { attempt.index = 0; }
/// ```
pub struct SeriesAttempt {
    /// Original fixed plan position, zero through two.
    index: u8,
    /// Sole privately transferred result, issued-without-report history, or
    /// explicit non-start reason.
    state: AttemptState,
    /// Actual retired request identity, including terminal outcomes without facts.
    identity: Option<Arc<()>>,
}

impl SeriesAttempt {
    /// Create a private empty position from a code-owned fixed plan index.
    fn empty(index: u8) -> Self {
        Self {
            index,
            state: AttemptState::NotStarted(SeriesNotStartedCause::PrimaryFailure),
            identity: None,
        }
    }

    /// Return the immutable original position, zero through two.
    #[must_use]
    pub const fn index(&self) -> u8 {
        self.index
    }

    /// Borrow only this position's actual transferred terminal report.
    #[must_use]
    pub const fn report(&self) -> Option<&SlotReport> {
        match &self.state {
            AttemptState::Report { report, .. } => Some(report),
            AttemptState::NotStarted(_) | AttemptState::IssuedUnreported { .. } => None,
        }
    }

    /// Return original local instants only with this position's terminal report.
    #[must_use]
    pub const fn timing(&self) -> Option<SeriesAttemptTiming> {
        match &self.state {
            AttemptState::Report { timing, .. } => Some(*timing),
            AttemptState::NotStarted(_) | AttemptState::IssuedUnreported { .. } => None,
        }
    }

    /// Return a typed reason only when no request was registered here.
    #[must_use]
    pub const fn not_started_cause(&self) -> Option<SeriesNotStartedCause> {
        match self.state {
            AttemptState::NotStarted(cause) => Some(cause),
            AttemptState::IssuedUnreported { .. } | AttemptState::Report { .. } => None,
        }
    }

    /// Return the original socket registration when chronology or transfer failed.
    /// The reading can precede the run origin or the previous terminal reading.
    /// It supplies no persistent Q attempt time, native send or completion evidence.
    #[must_use]
    pub const fn unreported_registration_at(&self) -> Option<Instant> {
        match self.state {
            AttemptState::IssuedUnreported { registered_at } => Some(registered_at),
            AttemptState::NotStarted(_) | AttemptState::Report { .. } => None,
        }
    }
}

impl fmt::Debug for SeriesAttempt {
    /// Redact its terminal payload, retaining only the fixed type family.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SeriesAttempt { .. }")
    }
}

/// Closed admission state; transport collection cannot create statistical samples.
enum StatisticalAdmission {
    /// Physical/date/quality admission is not implemented by this source owner.
    Unavailable,
}

/// Final monotonic observation, independent of collection and both timer results.
enum SeriesClose {
    /// Private intermediate state before the outer driver releases its resources.
    Pending,
    /// The reading enclosed the origin and every retained attempt.
    Ordered(Duration),
    /// Preserve only the diagnostic elapsed time, saturated at the origin.
    Reversed(Duration),
}

/// Owned partial or complete historical series after timer/runtime cleanup.
///
/// No source quality, physical accuracy or admitted statistical sample is supplied.
/// ```compile_fail,E0616
/// use nevrotick_engine::SeriesReport;
/// fn rewrite(mut report: SeriesReport) { report.primary_failure = None; }
/// ```
#[must_use = "inspect series completion and retained failure causes"]
pub struct SeriesReport {
    /// Actual shared execution identity/origin, retaining no native resource.
    context: Arc<RunClockContext>,
    /// Original checked managed-source context, including when no slot has facts.
    /// This is immutable history and grants no current source or sample authority.
    source_context: Option<super::source_policy::SourceContext>,
    /// Immutable configured source endpoint for this series only.
    peer: SocketAddr,
    /// All three original positions, including explicit not-started ones.
    attempts: [SeriesAttempt; ATTEMPTS],
    /// Validated collection decision, retained independently of timer cleanup.
    collection_end: SeriesEnd,
    /// Original primary failure; cleanup cannot replace or erase it.
    primary_failure: Option<FailureSummary>,
    /// Independently retained stop-timer cleanup cause.
    stop_cleanup_failure: Option<FailureSummary>,
    /// Independently retained invalidation-timer cleanup cause.
    invalidate_cleanup_failure: Option<FailureSummary>,
    /// Only the outer driver observes completion after resource teardown.
    close: SeriesClose,
    /// Explicit unavailable statistical admission, distinct from transport success.
    admission: StatisticalAdmission,
}

impl SeriesReport {
    /// Borrow all original planned positions without recomputation or effects.
    #[must_use]
    pub const fn attempts(&self) -> &[SeriesAttempt; ATTEMPTS] {
        &self.attempts
    }
    /// Seal the original history after teardown. A late cleanup does not change
    /// a collection deadline. A clock reversal must prevent reuse even on Stop.
    fn complete_at(mut self, observed: Instant) -> Self {
        let elapsed: Option<Duration> = observed.checked_duration_since(self.context.origin);
        let enclosed: bool =
            self.attempts
                .iter()
                .all(|attempt: &SeriesAttempt| match &attempt.state {
                    AttemptState::NotStarted(_) => true,
                    AttemptState::IssuedUnreported { registered_at } => *registered_at <= observed,
                    // Transfer already required registration at or before this terminal.
                    AttemptState::Report { timing, .. } => timing.terminal_at() <= observed,
                });
        self.close = match elapsed {
            // Windows checked subtraction can map a slightly earlier reading
            // to zero. Compare instants directly before accepting even a tie.
            Some(duration) if observed >= self.context.origin && enclosed => {
                SeriesClose::Ordered(duration)
            }
            other => SeriesClose::Reversed(other.unwrap_or_default()),
        };
        self
    }

    /// Return the whole-series outcome including cleanup and final chronology.
    #[must_use]
    pub const fn end(&self) -> SeriesEnd {
        if matches!(self.close, SeriesClose::Reversed(_))
            || self.stop_cleanup_failure.is_some()
            || self.invalidate_cleanup_failure.is_some()
        {
            SeriesEnd::Failure
        } else {
            self.collection_end
        }
    }
    /// Return the validated collection decision before independent timer cleanup.
    /// Primary failures and incomplete Completed decisions are already reconciled.
    #[must_use]
    pub const fn collection_end(&self) -> SeriesEnd {
        self.collection_end
    }
    /// Return the separately retained primary cause, if any.
    #[must_use]
    pub const fn primary_failure(&self) -> Option<FailureSummary> {
        self.primary_failure
    }
    /// Return the stop job's actual cleanup failure, if any.
    #[must_use]
    pub const fn stop_cleanup_failure(&self) -> Option<FailureSummary> {
        self.stop_cleanup_failure
    }
    /// Return the invalidation job's actual cleanup failure, if any.
    #[must_use]
    pub const fn invalidate_cleanup_failure(&self) -> Option<FailureSummary> {
        self.invalidate_cleanup_failure
    }
    /// Return the actual origin captured before runtime and native setup.
    #[must_use]
    pub fn origin(&self) -> Instant {
        self.context.origin
    }
    /// Borrow the original managed source even if no request produced facts.
    /// This history grants no current source, trust or statistical authority.
    /// Unmanaged laboratory acquisitions return `None`.
    #[must_use]
    pub const fn source_identity(&self) -> Option<&SourceIdentity> {
        match &self.source_context {
            Some(context) => Some(context.identity()),
            None => None,
        }
    }
    /// Borrow the exact configuration issued for this series, when present.
    /// A later replacement cannot rewrite this history or authorize new work.
    #[must_use]
    pub const fn source_configuration(&self) -> Option<&SourceConfigurationSnapshot> {
        match &self.source_context {
            Some(context) => context.configuration(),
            None => None,
        }
    }
    /// Return the configured loopback endpoint, without server-authentication claims.
    #[must_use]
    pub const fn peer_endpoint(&self) -> SocketAddr {
        self.peer
    }
    /// Return the diagnostic elapsed nanoseconds, saturating at zero before
    /// the origin. Use [`Self::checked_done_elapsed_ns`] for an ordered reading.
    #[must_use]
    pub const fn done_elapsed_ns(&self) -> u128 {
        match self.close {
            SeriesClose::Pending => 0,
            SeriesClose::Ordered(elapsed) | SeriesClose::Reversed(elapsed) => elapsed.as_nanos(),
        }
    }
    /// Return elapsed nanoseconds through teardown only when the final reading
    /// encloses the origin, all registrations and all retained first terminals.
    /// This says nothing about timer success, clock accuracy or sample freshness.
    #[must_use]
    pub const fn checked_done_elapsed_ns(&self) -> Option<u128> {
        match self.close {
            SeriesClose::Ordered(elapsed) => Some(elapsed.as_nanos()),
            SeriesClose::Pending | SeriesClose::Reversed(_) => None,
        }
    }
    /// This acquisition slice never admits a statistical sample.
    #[must_use]
    pub const fn admitted_sample_count(&self) -> usize {
        match self.admission {
            StatisticalAdmission::Unavailable => 0,
        }
    }
    /// This unauthenticated acquisition slice never supplies eligible samples.
    #[must_use]
    pub const fn eligible_sample_count(&self) -> usize {
        match self.admission {
            StatisticalAdmission::Unavailable => 0,
        }
    }
}

impl fmt::Debug for SeriesReport {
    /// Redact origin, endpoint, captures, request identities and numerical payloads.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SeriesReport { .. }")
    }
}

/// Actual request/socket association copied only from the exclusive live owner.
struct RequestOwner {
    /// Original actual managed source and its jointly issued configuration.
    source_context: Option<super::source_policy::SourceContext>,
    /// Fixed original series position.
    index: u8,
    /// Actual socket/request identity, distinct from its numeric endpoint.
    identity: Arc<()>,
    /// Actual series identity and shared pre-runtime origin.
    context: Arc<RunClockContext>,
    /// Original successful Tokio socket registration for this request.
    registered_at: Instant,
    /// Actual checked destination retained by the request.
    peer: SocketAddr,
    /// Actual socket's original bound local endpoint.
    local: SocketAddr,
    /// Original immutable experimental declaration.
    profile: Option<ExperimentalProfile>,
}

impl RequestOwner {
    /// Borrow the actual live request's identity/context without cloning its socket.
    fn from_slot(index: u8, slot: &LiveSlot) -> Self {
        Self {
            source_context: slot.policy.source_context(),
            index,
            identity: Arc::clone(&slot.identity),
            context: Arc::clone(&slot.run_context),
            registered_at: slot.registered_at,
            peer: slot.peer,
            local: slot.local,
            profile: slot.profile,
        }
    }

    /// Compare complete actual request association; equal endpoints alone never pass.
    fn same_request(&self, other: &Self) -> bool {
        let Self {
            source_context,
            index,
            identity,
            context,
            registered_at,
            peer,
            local,
            profile,
        } = self;
        let Self {
            source_context: other_source,
            index: other_index,
            identity: other_identity,
            context: other_context,
            registered_at: other_registered_at,
            peer: other_peer,
            local: other_local,
            profile: other_profile,
        } = other;
        super::source_policy::SourceContext::same_optional(
            source_context.as_ref(),
            other_source.as_ref(),
        ) && index == other_index
            && Arc::ptr_eq(identity, other_identity)
            && Arc::ptr_eq(context, other_context)
            && registered_at == other_registered_at
            && peer == other_peer
            && local == other_local
            && profile == other_profile
    }
}

/// Move-only terminal transfer, never constructible from public copied scalars.
struct Completion {
    /// Actual request that was retired before its socket was dropped.
    owner: RequestOwner,
    /// Same request's owned terminal report and optional actual transport facts.
    report: SlotReport,
}

/// Sole receiving transaction owner; prior positions cannot be overwritten.
struct SeriesReceiver {
    /// Original prepared source/configuration, never defined by returned data.
    source_context: Option<super::source_policy::SourceContext>,
    /// Actual shared series context created during this execution.
    context: Arc<RunClockContext>,
    /// Immutable configured source endpoint.
    peer: SocketAddr,
    /// Immutable optional experimental declaration for every issued request.
    profile: Option<ExperimentalProfile>,
    /// Next original position eligible for issue/transfer, at most three.
    next: usize,
    /// At most one outstanding actual request descriptor, retaining no socket.
    issued: Option<RequestOwner>,
    /// Privately associated historical positions, replaced only by matching moves.
    attempts: [SeriesAttempt; ATTEMPTS],
}

impl SeriesReceiver {
    /// Initialize three empty positions without native work or sample admission.
    fn new(
        context: Arc<RunClockContext>,
        peer: SocketAddr,
        profile: Option<ExperimentalProfile>,
        source_policy: &super::source_policy::SourceMode,
    ) -> Self {
        Self {
            source_context: source_policy.source_context(),
            context,
            peer,
            profile,
            next: 0,
            issued: None,
            attempts: [
                SeriesAttempt::empty(0),
                SeriesAttempt::empty(1),
                SeriesAttempt::empty(2),
            ],
        }
    }

    /// Check registration identity independently of its clock reading. A match
    /// permits attribution of setup history only, without issuing a request.
    fn matches_registration(&self, owner: &RequestOwner) -> bool {
        usize::from(owner.index) == self.next
            && self.next < ATTEMPTS
            && self.issued.is_none()
            && Arc::ptr_eq(&owner.context, &self.context)
            && owner.peer == self.peer
            && owner.profile == self.profile
            && super::source_policy::SourceContext::same_optional(
                owner.source_context.as_ref(),
                self.source_context.as_ref(),
            )
            && !self.attempts.iter().any(|attempt: &SeriesAttempt| {
                attempt
                    .identity
                    .as_ref()
                    .is_some_and(|identity: &Arc<()>| Arc::ptr_eq(identity, &owner.identity))
            })
    }

    /// Retain only the next actual request in the same immutable series context.
    /// # Errors
    /// Reject duplicate, foreign, out-of-order or overlapping registration
    /// without altering prior state.
    fn issue(&mut self, owner: RequestOwner) -> Result<(), PilotError> {
        if !self.matches_registration(&owner) || owner.registered_at < self.context.origin {
            return Err(PilotError::InternalState);
        }
        let previous_chronology_invalid: bool = self.next.checked_sub(1).is_some_and(|previous| {
            self.attempts
                .get(previous)
                .and_then(SeriesAttempt::timing)
                .is_none_or(|timing| owner.registered_at < timing.terminal_at())
        });
        if previous_chronology_invalid {
            return Err(PilotError::InternalState);
        }
        self.issued = Some(owner);
        Ok(())
    }

    /// Move one actual completion using its original terminal control checkpoint.
    /// # Errors
    /// Reject duplicate, foreign or stale transfers and observations outside
    /// their attempt. Retain the pending owner and all earlier positions.
    fn receive(&mut self, completion: Completion, state: Control) -> Result<(), PilotError> {
        let expected = self.issued.as_ref().ok_or(PilotError::InternalState)?;
        let timing: SeriesAttemptTiming = SeriesAttemptTiming {
            registered_at: completion.owner.registered_at,
            terminal_at: completion.report.terminal_at,
        };
        let status = completion.report.status();
        let checkpoint_matches = if state.stop {
            status == Status::Stopped
        } else if state.epoch != 0 {
            status == Status::Stale
        } else {
            !matches!(status, Status::Stopped | Status::Stale)
        };
        let facts_match = completion.report.facts().is_none_or(|facts| {
            Arc::ptr_eq(&facts.identity, &completion.owner.identity)
                && Arc::ptr_eq(&facts.run_context, &completion.owner.context)
                && facts.peer == completion.owner.peer
                && facts.local == completion.owner.local
                && facts.profile == completion.owner.profile
                && super::source_policy::SourceContext::same_optional(
                    facts.source_context.as_ref(),
                    completion.owner.source_context.as_ref(),
                )
        });
        if !expected.same_request(&completion.owner)
            || !checkpoint_matches
            || !facts_match
            || completion.report.slot != completion.owner.index
            || completion.report.local != completion.owner.local
            || !completion
                .report
                .timing_within_attempt(timing.registered_at)
        {
            return Err(PilotError::InternalState);
        }
        let next = self
            .next
            .checked_add(1)
            .filter(|next| *next <= ATTEMPTS)
            .ok_or(PilotError::InternalState)?;
        let position = self
            .attempts
            .get_mut(self.next)
            .ok_or(PilotError::InternalState)?;
        if !matches!(position.state, AttemptState::NotStarted(_)) {
            return Err(PilotError::InternalState);
        }
        position.identity = Some(Arc::clone(&completion.owner.identity));
        position.state = AttemptState::Report {
            report: completion.report,
            timing,
        };
        self.issued = None;
        self.next = next;
        Ok(())
    }

    /// Record an attributable registration only in its still-empty position.
    /// This never advances the cursor or creates a pending request or timing pair.
    fn retain_unreported(&mut self, owner: RequestOwner) {
        if let Some(position) = self.attempts.get_mut(self.next)
            && position.index == owner.index
            && position.identity.is_none()
            && matches!(position.state, AttemptState::NotStarted(_))
        {
            position.identity = Some(owner.identity);
            position.state = AttemptState::IssuedUnreported {
                registered_at: owner.registered_at,
            };
        }
    }

    /// Finish immediately after failed issue of the driver's registered socket.
    /// Preserve matching setup history even when its chronology prevented issue.
    /// Foreign or duplicate proposals cannot acquire a position on this path.
    fn finish_refused_registration(
        mut self,
        index: u8,
        slot: &LiveSlot,
        error: PilotError,
    ) -> SeriesReport {
        let owner: RequestOwner = RequestOwner::from_slot(index, slot);
        if self.matches_registration(&owner) {
            self.retain_unreported(owner);
        }
        self.finish(SeriesEnd::Failure, Some(error))
    }

    /// Publish retained positions and classify the remainder. A registered
    /// socket without a terminal report stays separate from an unstarted request.
    fn finish(mut self, mut end: SeriesEnd, mut primary: Option<PilotError>) -> SeriesReport {
        let issued: Option<RequestOwner> = self.issued.take();
        if let Some(owner) = issued {
            end = SeriesEnd::Failure;
            primary = primary.or(Some(PilotError::InternalState));
            self.retain_unreported(owner);
        }
        if end == SeriesEnd::Completed && self.next != ATTEMPTS {
            end = SeriesEnd::Failure;
            primary = primary.or(Some(PilotError::InternalState));
        }
        if primary.is_some() {
            end = SeriesEnd::Failure;
        }
        let cause = match end {
            SeriesEnd::Stopped => SeriesNotStartedCause::Stopped,
            SeriesEnd::Stale => SeriesNotStartedCause::Stale,
            SeriesEnd::SeriesDeadline => SeriesNotStartedCause::SeriesDeadline,
            SeriesEnd::Completed | SeriesEnd::Failure => SeriesNotStartedCause::PrimaryFailure,
        };
        for attempt in &mut self.attempts {
            if matches!(attempt.state, AttemptState::NotStarted(_)) {
                attempt.state = AttemptState::NotStarted(cause);
            }
        }
        SeriesReport {
            context: self.context,
            source_context: self.source_context,
            peer: self.peer,
            attempts: self.attempts,
            collection_end: end,
            primary_failure: primary.map(FailureSummary::capture),
            stop_cleanup_failure: None,
            invalidate_cleanup_failure: None,
            close: SeriesClose::Pending,
            admission: StatisticalAdmission::Unavailable,
        }
    }
}

/// Select control retirement before checking the unchanged whole-series deadline.
fn series_end(state: Control, now: Instant, deadline: Instant) -> Option<SeriesEnd> {
    if state.stop {
        Some(SeriesEnd::Stopped)
    } else if state.epoch != 0 {
        Some(SeriesEnd::Stale)
    } else if now >= deadline {
        Some(SeriesEnd::SeriesDeadline)
    } else {
        None
    }
}

/// Sample current controls and time at one serialized summary checkpoint.
///
/// The short read guard prevents control publication during time sampling and
/// pure classification. Release it before any callback, effect or await. A
/// control update serialized afterward cannot revise the selected summary.
fn current_series_end(
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
) -> Option<SeriesEnd> {
    let state = control.borrow_and_update();
    let end = series_end(*state, Instant::now(), deadline);
    drop(state);
    end
}

/// Private notification boundaries around a post-transfer summary decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SeriesCheckpointPhase {
    /// Historical transfer is complete; the summary has not sampled controls.
    Before,
    /// The summary is selected and its read guard has been released.
    After,
}

/// Check request deadline arithmetic without resetting the original total bound.
/// # Errors
/// Reject overflowing request arithmetic before creating a request socket.
fn request_deadline(
    start: Instant,
    lifetime: Duration,
    total: Instant,
) -> Result<Instant, PilotError> {
    Ok(start
        .checked_add(lifetime)
        .ok_or(PilotError::DeadlineOverflow)?
        .min(total))
}

/// Retire an unfinished request under the actual latest control/deadline snapshot.
fn refresh_slot(slot: &mut LiveSlot, state: Control, now: Instant, deadline: Instant) {
    if state.stop {
        slot.finish(TerminalOutcome::Stopped);
    } else if state.epoch != 0 {
        slot.finish(TerminalOutcome::Stale);
    }
    if now >= deadline {
        slot.expire();
    }
    refresh_source_policy(slot);
}

/// One selected operation, with no borrowed buffer or pending receive future.
enum SeriesWake {
    /// Relevant source policy changed, its send floor arrived, or lock custody was released.
    SourcePolicy,
    /// The watch changed or closed.
    Control(bool),
    /// This request's bounded deadline became ready.
    Deadline,
    /// Socket readiness; the native send still requires a fresh owner guard.
    Writable(std::io::Result<()>),
    /// Completed native receive and its adjacent original capture bracket.
    Read(SeriesRead),
}

/// One completed receive and its adjacent capture; no buffer or future escapes.
struct SeriesRead {
    /// Actual native read classification, bounded by the original receive buffer.
    result: NativeReadOutcome,
    /// Original adjacent clock observations.
    read: ApplicationClockCapture,
}

/// Await one bounded request; dropped receive futures cannot escape this owner.
async fn next_series_wake(
    slot: &mut LiveSlot,
    buffer: &mut [u8; RECEIVE_BYTES],
    control: &mut watch::Receiver<Control>,
    open: bool,
    mut timer: Pin<&mut Sleep>,
) -> SeriesWake {
    let receive = slot.can_receive();
    let writable = slot.can_send();
    tokio::select! { biased;
        changed = control.changed(), if open => SeriesWake::Control(changed.is_ok()),
        () = &mut timer => SeriesWake::Deadline,
        () = slot.policy.wake() => SeriesWake::SourcePolicy,
        result = slot.socket.recv_from(buffer), if receive => {
            let read: ApplicationClockCapture = ApplicationClockCapture::capture();
            SeriesWake::Read(SeriesRead { result: classify_read_result(NativeDatagramPlatform::current(), result), read })
        },
        result = slot.socket.writable(), if writable => SeriesWake::Writable(result),
    }
}

/// Publish an actual staged reply only after a fresh serialized owner checkpoint.
///
/// Staging supplies no current permission: controls and the processing deadline
/// are read here after all semantic/measurement work, with no await before commit.
/// Refusal preserves prior payloads and irreversibly retires an invalidated request.
#[must_use = "retain or explicitly reject the outstanding reply"]
fn try_publish_series_reply(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    staged: Result<StagedReply, Rejection>,
    deadline: Instant,
) -> (Control, Option<StagedReply>) {
    #[cfg(test)]
    let observer = slot.test_final_guard_observer.clone();
    let first_read: InstantRead = InstantRead::hardware();
    #[cfg(test)]
    let first_read: InstantRead = slot
        .test_serial_reads
        .as_ref()
        .map_or(first_read, SerialReads::first);
    try_publish_series_reply_observing(
        slot,
        control,
        staged,
        deadline,
        first_read,
        || {
            #[cfg(test)]
            if let Some(value) = &observer {
                value.observe(TestFinalGuardEvent::ReplyBefore);
            }
        },
        || {
            #[cfg(test)]
            if let Some(value) = &observer {
                value.observe(TestFinalGuardEvent::ReplyAfter);
            }
        },
    )
}

/// Exercise the serial entry with one modeled reading and a withdrawal point.
/// Retain the actual final guard, policy read and contention disposition.
#[cfg(test)]
#[must_use = "inspect the final control state and any outstanding reply"]
pub(super) fn test_series_processing_entry(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    staged: Result<StagedReply, Rejection>,
    deadline: Instant,
    first_read: InstantRead,
    before_final_guard: impl FnOnce(),
) -> (Control, Option<StagedReply>) {
    try_publish_series_reply_observing(
        slot,
        control,
        staged,
        deadline,
        first_read,
        before_final_guard,
        || {},
    )
}

/// Run the same publication with bounded invocation-local checkpoint observers.
/// The callbacks run outside watch/policy custody, immediately before the final
/// control guard and after that guard has completed. Production supplies no-ops;
/// observers grant no permission, terminal outcome or completion acknowledgement.
#[must_use = "retain or explicitly reject the outstanding reply"]
fn try_publish_series_reply_observing(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    staged: Result<StagedReply, Rejection>,
    deadline: Instant,
    first_read: InstantRead,
    before_final_guard: impl FnOnce(),
    after_final_guard: impl FnOnce(),
) -> (Control, Option<StagedReply>) {
    if let Err(reason) = &staged {
        slot.last_rejection = Some(*reason);
        slot.rejected += 1;
    }
    let state: Control = latest(control);
    let processing: Instant = first_read.read();
    refresh_slot(slot, state, processing, deadline);
    if slot.done() {
        if staged.is_ok() {
            slot.rejected += 1;
        }
    } else if let Ok(candidate) = staged {
        let candidate: StagedReply = candidate.begin_processing(processing);
        before_final_guard();
        let (observed, result): (Control, ReplyCommit) =
            try_publish_under_control(slot, control, &candidate, deadline);
        after_final_guard();
        return (observed, result.retain(candidate));
    }
    (state, None)
}

/// Observe current control and admit the same candidate under that read guard.
/// On contention the caller retains the original candidate until the next wake.
fn try_publish_under_control(
    slot: &mut LiveSlot,
    control: &watch::Receiver<Control>,
    candidate: &StagedReply,
    deadline: Instant,
) -> (Control, ReplyCommit) {
    let current: watch::Ref<'_, Control> = control.borrow();
    let result: ReplyCommit = if current.stop {
        slot.rejected += 1;
        slot.finish(TerminalOutcome::Stopped);
        ReplyCommit::Finished
    } else if current.epoch != 0 {
        slot.rejected += 1;
        slot.finish(TerminalOutcome::Stale);
        ReplyCommit::Finished
    } else {
        #[cfg(not(test))]
        let (processing, policy_read): (Instant, InstantRead) =
            (Instant::now(), InstantRead::hardware());
        #[cfg(test)]
        let (processing, policy_read): (Instant, InstantRead) =
            slot.test_serial_reads.as_ref().map_or_else(
                || (Instant::now(), InstantRead::hardware()),
                SerialReads::guarded,
            );
        try_commit_reply(slot, candidate, processing, deadline, policy_read)
    };
    (*current, result)
}

/// Classify an unretained staged reply in direct synchronous controls.
#[cfg(test)]
fn publish_series_reply(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    staged: Result<StagedReply, Rejection>,
    deadline: Instant,
) -> Control {
    let (state, retained): (Control, Option<StagedReply>) =
        try_publish_series_reply(slot, control, staged, deadline);
    if retained.is_some() {
        slot.rejected += 1;
    }
    state
}

/// Exercise one synchronous publication checkpoint with direct test observations.
#[cfg(test)]
fn publish_series_reply_observing(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    staged: Result<StagedReply, Rejection>,
    deadline: Instant,
    before_final_guard: impl FnOnce(),
    after_final_guard: impl FnOnce(),
) -> Control {
    let (state, retained): (Control, Option<StagedReply>) = try_publish_series_reply_observing(
        slot,
        control,
        staged,
        deadline,
        InstantRead::hardware(),
        before_final_guard,
        after_final_guard,
    );
    if retained.is_some() {
        slot.rejected += 1;
    }
    state
}

/// Charge each consumed native datagram once and stage only its whole payload.
/// A retired slot retains its terminal state and can preserve an earlier
/// capture. I/O and truncation are consumed here. Stage pending reads under the original request
/// cutoff and return their parse result for publication.
fn stage_selected_series_reply(
    slot: &mut LiveSlot,
    selected: SeriesRead,
    buffer: &[u8; RECEIVE_BYTES],
    limits: FrameLimits,
    deadline: Instant,
) -> Option<Result<StagedReply, Rejection>> {
    let SeriesRead { result, read } = selected;
    let actual = charge_selected_datagram(slot, &result);
    if slot.done() {
        if let NativeReadOutcome::Datagram { length, source } = result
            && let Some(bytes) = buffer.get(..length)
        {
            let datagram: ReadDatagram<'_> = ReadDatagram {
                bytes,
                source,
                read,
            };
            observe_retired_reply(slot, &datagram, limits, deadline);
        }
        if actual {
            slot.rejected += 1;
        }
        return None;
    }
    match result {
        NativeReadOutcome::Datagram { length, source } => {
            if let Some(bytes) = buffer.get(..length) {
                let datagram: ReadDatagram<'_> = ReadDatagram {
                    bytes,
                    source,
                    read,
                };
                return Some(stage_observed_reply(slot, &datagram, limits, deadline));
            }
            slot.last_rejection = Some(Rejection::Length);
            slot.rejected += 1;
        }
        NativeReadOutcome::ConsumedOversize => {
            slot.last_rejection = Some(Rejection::Length);
            slot.rejected += 1;
        }
        NativeReadOutcome::Io(cause) => slot.finish(TerminalOutcome::Io(IoOutcome::Native(cause))),
    }
    None
}

/// Exercise the charge and final publication for direct synchronous controls.
#[cfg(test)]
fn handle_series_read(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    selected: SeriesRead,
    buffer: &[u8; RECEIVE_BYTES],
    limits: FrameLimits,
    deadline: Instant,
    state: Control,
) -> Control {
    stage_selected_series_reply(slot, selected, buffer, limits, deadline).map_or(state, |staged| {
        publish_series_reply(slot, control, staged, deadline)
    })
}

/// The existing request cutoff and its already pinned wake source.
struct SerialReadWindow<'timer> {
    /// The original deadline passed to every final publication check.
    deadline: Instant,
    /// Borrow the current request timer without starting another duration.
    timer: Pin<&'timer mut Sleep>,
}

/// Complete a serial read or retain its single charged candidate on contention.
/// While retaining it, only control, the original timer and the enrolled release
/// can make progress. Neither socket I/O nor the normal policy refresh owns it.
async fn drive_serial_read(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    selected: SeriesRead,
    buffer: &[u8; RECEIVE_BYTES],
    limits: FrameLimits,
    mut window: SerialReadWindow<'_>,
    mut state: Control,
) -> Control {
    let Some(staged): Option<Result<StagedReply, Rejection>> =
        stage_selected_series_reply(slot, selected, buffer, limits, window.deadline)
    else {
        return state;
    };
    let mut retained: Option<StagedReply>;
    (state, retained) = try_publish_series_reply(slot, control, staged, window.deadline);
    let mut control_open: bool = true;
    while let Some(candidate) = retained {
        tokio::select! { biased;
            changed = control.changed(), if control_open => {
                control_open = changed.is_ok();
            }
            () = window.timer.as_mut() => {}
            () = slot.policy.wait_for_reply_release() => {
                // Repeated immediate releases must yield to other tasks on this runtime.
                tokio::task::yield_now().await;
            }
        }
        // Go directly to current control, cutoff and policy on every retry.
        // The original dispatch observer has already run.
        let (observed, result): (Control, ReplyCommit) =
            try_publish_under_control(slot, control, &candidate, window.deadline);
        state = observed;
        retained = result.retain(candidate);
    }
    state
}

/// Route a selected test datagram through the serial driver with its original cutoff.
/// # Errors
/// Preserve the real frame-limit constructor's refusal.
#[cfg(test)]
pub(super) async fn test_drive_serial_read(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    result: NativeReadOutcome,
    read: SoftwareClock,
    buffer: &[u8; RECEIVE_BYTES],
    deadline: Instant,
) -> Result<Control, PilotError> {
    let state: Control = latest(control);
    let limits: FrameLimits =
        FrameLimits::new(PACKET_BYTES, 0).map_err(|_| PilotError::WireSetup)?;
    let timer: Sleep = sleep_until(TokioInstant::from_std(deadline));
    tokio::pin!(timer);
    Ok(drive_serial_read(
        slot,
        control,
        SeriesRead {
            result,
            read: ApplicationClockCapture::software_only(read),
        },
        buffer,
        limits,
        SerialReadWindow {
            deadline,
            timer: timer.as_mut(),
        },
        state,
    )
    .await)
}

/// Handle one observed writable result at the current exclusive owner boundary.
/// A retired slot preserves the input snapshot without another watch read or I/O.
/// Otherwise refresh the latest control/deadline once before the original native
/// send or native-error retirement; no await or operation escapes this owner.
fn handle_series_writable(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    result: std::io::Result<()>,
    deadline: Instant,
    state: Control,
) -> Control {
    #[cfg(test)]
    let observer = slot.test_final_guard_observer.clone();
    handle_series_writable_observing(
        slot,
        control,
        result,
        deadline,
        state,
        || {
            #[cfg(test)]
            if let Some(value) = &observer {
                value.observe(TestFinalGuardEvent::WritableBefore);
            }
        },
        || {
            #[cfg(test)]
            if let Some(value) = &observer {
                value.observe(TestFinalGuardEvent::WritableAfter);
            }
        },
    )
}

/// Observe only the unguarded boundaries around the original concrete sender.
/// A pre-existing terminal slot or a native-error result invokes no observer.
/// Production supplies no-ops; no callback runs under final control/policy custody.
fn handle_series_writable_observing(
    slot: &mut LiveSlot,
    control: &mut watch::Receiver<Control>,
    result: std::io::Result<()>,
    deadline: Instant,
    mut state: Control,
    before_final_guard: impl FnOnce(),
    after_final_guard: impl FnOnce(),
) -> Control {
    if !slot.done() {
        state = latest(control);
        refresh_slot(slot, state, Instant::now(), deadline);
        if !slot.done() {
            match result {
                Ok(()) => {
                    before_final_guard();
                    state = attempt_send(slot, deadline, control);
                    after_final_guard();
                }
                Err(error) => slot.finish(TerminalOutcome::Io(IoOutcome::Native(
                    IoCause::capture(&error),
                ))),
            }
        }
    }
    state
}

/// Drive one one-way request and retain the last exclusive transfer checkpoint.
///
/// Return immediately on terminal commit, without refreshing that snapshot:
/// control published afterward cannot erase historical completion. The series
/// owner separately resamples controls for its summary and before later setup.
async fn run_request(
    mut slot: LiveSlot,
    control: &mut watch::Receiver<Control>,
    deadline: Instant,
    limits: FrameLimits,
) -> (LiveSlot, Control) {
    let mut buffer = [0; RECEIVE_BYTES];
    let timer = sleep_until(TokioInstant::from_std(deadline));
    tokio::pin!(timer);
    let mut open = true;
    loop {
        let mut state = latest(control);
        refresh_slot(&mut slot, state, Instant::now(), deadline);
        if slot.done() {
            return (slot, state);
        }
        let wake = next_series_wake(&mut slot, &mut buffer, control, open, timer.as_mut()).await;
        state = latest(control);
        refresh_slot(&mut slot, state, Instant::now(), deadline);
        match wake {
            SeriesWake::SourcePolicy => {}
            SeriesWake::Control(value) => open = value,
            SeriesWake::Deadline => slot.expire(),
            SeriesWake::Writable(result) => {
                state = handle_series_writable(&mut slot, control, result, deadline, state);
            }
            SeriesWake::Read(selected) => {
                state = drive_serial_read(
                    &mut slot,
                    control,
                    selected,
                    &buffer,
                    limits,
                    SerialReadWindow {
                        deadline,
                        timer: timer.as_mut(),
                    },
                    state,
                )
                .await;
            }
        }
        if slot.done() {
            return (slot, state);
        }
    }
}

/// Inputs to the one actual bind/registration operation for a planned request.
#[derive(Clone)]
struct RequestSetup {
    /// The actual session binding; no fresh request can default a managed series to lab mode.
    source_policy: super::source_policy::SourceMode,
    /// Immutable checked destination for this series.
    peer: SocketAddr,
    /// This planned request's separately admitted opaque token packet.
    packet: [u8; PACKET_BYTES],
    /// Original optional checked experimental declaration.
    profile: Option<ExperimentalProfile>,
    /// Actual common series identity/origin, never a caller label.
    context: Arc<RunClockContext>,
    /// Notification already bound to the actual originating prepared series.
    #[cfg(test)]
    test_final_guard_observer: Option<TestFinalGuardObserver>,
}

/// Bind and register exactly one fresh socket through the unchanged native owners.
/// # Errors
/// Preserve the original typed bind/nonblocking/address/registration cause.
fn setup_request(setup: RequestSetup) -> Result<LiveSlot, PilotError> {
    setup
        .source_policy
        .admit()
        .map_err(PilotError::SourcePolicy)?;
    let mut request = prepare_slot(setup.peer, setup.packet)?;
    request.source_policy = setup.source_policy;
    request.profile = setup.profile;
    let slot = LiveSlot::from_prepared(request, setup.context)?;
    #[cfg(test)]
    let slot = {
        let mut observed = slot;
        observed.test_final_guard_observer = setup.test_final_guard_observer;
        observed
    };
    Ok(slot)
}

/// Execute exactly three planned sequential requests, preserving every prior record.
/// Private setup and checkpoint notifications support bounded causal controls.
/// Notifications cannot select a summary or fabricate a transferred completion;
/// the public path uses the actual setup backend and an empty observer.
async fn run_series<F, O>(
    mut prepared: PreparedSeries,
    mut receiver: SeriesReceiver,
    deadline: Instant,
    setup: &mut F,
    observe_checkpoint: &mut O,
) -> SeriesReport
where
    F: FnMut(RequestSetup) -> Result<LiveSlot, PilotError>,
    O: FnMut(u8, SeriesCheckpointPhase),
{
    let Ok(limits) = FrameLimits::new(PACKET_BYTES, 0) else {
        return receiver.finish(SeriesEnd::Failure, Some(PilotError::WireSetup));
    };
    for (index, packet) in prepared.packets.into_iter().enumerate() {
        if let Some(end) = current_series_end(&mut prepared.control, deadline) {
            return receiver.finish(end, None);
        }
        let request_end = match request_deadline(Instant::now(), prepared.request_timeout, deadline)
        {
            Ok(value) => value,
            Err(error) => return receiver.finish(SeriesEnd::Failure, Some(error)),
        };
        let plan = RequestSetup {
            source_policy: prepared.source_policy.clone(),
            peer: prepared.peer,
            packet,
            profile: prepared.profile,
            context: Arc::clone(&receiver.context),
            #[cfg(test)]
            test_final_guard_observer: TestFinalGuardObserver::from_prepared(&prepared),
        };
        let mut contention_wakes = 0;
        let slot = loop {
            if let Some(end) = current_series_end(&mut prepared.control, deadline) {
                return receiver.finish(end, None);
            }
            if matches!(
                &plan.source_policy,
                super::source_policy::SourceMode::Managed(_)
            ) && Instant::now() >= request_end
            {
                if let Some(end) = current_series_end(&mut prepared.control, deadline) {
                    return receiver.finish(end, None);
                }
                return receiver.finish(
                    SeriesEnd::Failure,
                    Some(PilotError::PolicyAdmissionDeadline),
                );
            }
            match setup(plan.clone()) {
                Ok(value) => break value,
                Err(PilotError::SourcePolicy(super::SourcePolicyError::Contended))
                    if matches!(
                        &plan.source_policy,
                        super::source_policy::SourceMode::Managed(_)
                    ) => {}
                Err(error) => return receiver.finish(SeriesEnd::Failure, Some(error)),
            }
            if contention_wakes == POLICY_SETUP_WAKE_CAP {
                return receiver
                    .finish(SeriesEnd::Failure, Some(PilotError::PolicyAdmissionBudget));
            }
            contention_wakes += 1;
            // Neither branch creates a socket or resets either original bound.
            // The coalesced hint registers before checking the actual policy.
            let retry = tokio::select! { biased;
                changed = prepared.control.changed() => {
                    if changed.is_err() {
                        return receiver.finish(SeriesEnd::Failure, Some(PilotError::InternalState));
                    }
                    continue;
                },
                () = sleep_until(TokioInstant::from_std(request_end)) => {
                    if let Some(end) = current_series_end(&mut prepared.control, deadline) {
                        return receiver.finish(end, None);
                    }
                    return receiver.finish(SeriesEnd::Failure, Some(PilotError::PolicyAdmissionDeadline));
                },
                result = plan.source_policy.retry_after_contention() => result,
            };
            if let Err(error) = retry {
                return receiver.finish(SeriesEnd::Failure, Some(PilotError::SourcePolicy(error)));
            }
            // A release is a hint rather than a reservation. Yield before a
            // fresh attempt so lock handoffs cannot make a synchronous spin.
            tokio::task::yield_now().await;
        };
        let Ok(position) = u8::try_from(index) else {
            return receiver.finish(SeriesEnd::Failure, Some(PilotError::InternalState));
        };
        if let Err(error) = receiver.issue(RequestOwner::from_slot(position, &slot)) {
            return receiver.finish_refused_registration(position, &slot, error);
        }
        let (slot, terminal_control) =
            run_request(slot, &mut prepared.control, request_end, limits).await;
        let owner = RequestOwner::from_slot(position, &slot);
        let report = match slot.into_report(position) {
            Ok(value) => value,
            Err(error) => return receiver.finish(SeriesEnd::Failure, Some(error)),
        };
        if let Err(error) = receiver.receive(Completion { owner, report }, terminal_control) {
            return receiver.finish(SeriesEnd::Failure, Some(error));
        }
        observe_checkpoint(position, SeriesCheckpointPhase::Before);
        let end = current_series_end(&mut prepared.control, deadline);
        observe_checkpoint(position, SeriesCheckpointPhase::After);
        if let Some(end) = end {
            return receiver.finish(end, None);
        }
    }
    receiver.finish(SeriesEnd::Completed, None)
}

/// Preserve each cleanup cause beside the owned partial report and primary cause.
fn reconcile_cleanup(
    mut report: SeriesReport,
    stop: Result<(), PilotError>,
    invalidate: Result<(), PilotError>,
) -> SeriesReport {
    report.stop_cleanup_failure = stop.err().map(FailureSummary::capture);
    report.invalidate_cleanup_failure = invalidate.err().map(FailureSummary::capture);
    report
}

/// Start at most two owned control jobs and reap both after every active outcome.
async fn run_series_owned(
    prepared: PreparedSeries,
    receiver: SeriesReceiver,
    deadline: Instant,
    stop_when: Option<Instant>,
    invalidate_when: Option<Instant>,
) -> SeriesReport {
    let handle = prepared.control_handle.clone();
    let stop_job = match start_timer(stop_when, handle.clone(), TimerAction::Stop) {
        Ok(job) => job,
        Err(error) => return receiver.finish(SeriesEnd::Failure, Some(error)),
    };
    let invalidate_job = start_timer(invalidate_when, handle, TimerAction::Invalidate);
    match invalidate_job {
        Ok(job) => {
            let mut setup = setup_request;
            let mut observe_checkpoint = |_, _| {};
            let report = run_series(
                prepared,
                receiver,
                deadline,
                &mut setup,
                &mut observe_checkpoint,
            )
            .await;
            let stop = finish_timer(stop_job).await;
            let invalidate = finish_timer(job).await;
            reconcile_cleanup(report, stop, invalidate)
        }
        Err(error) => {
            let report = receiver.finish(SeriesEnd::Failure, Some(error));
            reconcile_cleanup(report, finish_timer(stop_job).await, Ok(()))
        }
    }
}

/// Execute the fixed plan in one owned current-thread runtime and return all positions.
///
/// Origin precedes runtime/native setup. Once the runtime is active, setup and
/// cleanup failures return an owned partial report rather than discarding history.
/// Only the prepared acquisition is consumed; the immutable checked schedule is borrowed.
/// At most one socket, one 49-byte receive buffer and two control jobs are active.
/// No request is retransmitted, and each has the existing 64-send/64-read budgets.
/// Rust socket/runtime drop supplies no native Windows AFD-release qualification.
/// # Errors
/// Reject only entered-runtime, deadline-arithmetic or runtime-build failures that
/// occur before active execution; later primary/cleanup causes remain in the report.
///
/// ```no_run
/// use std::{net::SocketAddr, time::Duration};
/// use nevrotick_engine::{SeriesConfig, ControlSchedule, prepare_series, execute_series};
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let config = SeriesConfig::new(SocketAddr::from(([127,0,0,1],41001)), Duration::from_millis(100), Duration::from_secs(1))?;
/// let (prepared, control) = prepare_series(&config)?;
/// let report = execute_series(prepared, &ControlSchedule::new(None, None)?)?;
/// assert_eq!(report.attempts().len(), 3);
/// assert_eq!(report.admitted_sample_count(), 0);
/// drop(control);
/// # Ok(()) }
/// ```
pub fn execute_series(
    prepared: PreparedSeries,
    schedule: &ControlSchedule,
) -> Result<SeriesReport, PilotError> {
    execute_series_with_cutoff(prepared, schedule, None)
}

/// Execute the same series under an optional original owner cutoff.
///
/// The earlier of the owner cutoff and the series deadline governs every request
/// and final guard. When the owner cutoff has already elapsed, observe the
/// original control before returning the classified report without starting the
/// runtime or scheduled control jobs.
///
/// # Errors
/// Preserve the original entered-runtime, deadline-arithmetic and runtime-build
/// refusals before active work. Retain later failures in the original report.
pub(super) fn execute_series_with_cutoff(
    mut prepared: PreparedSeries,
    schedule: &ControlSchedule,
    owner_cutoff: Option<Instant>,
) -> Result<SeriesReport, PilotError> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(PilotError::EnteredRuntime);
    }
    let origin: Instant = Instant::now();
    let series_deadline: Instant = origin
        .checked_add(prepared.series_timeout)
        .ok_or(PilotError::DeadlineOverflow)?;
    let deadline: Instant = owner_cutoff.map_or(series_deadline, |cutoff: Instant| {
        cutoff.min(series_deadline)
    });
    let stop_when = schedule
        .stop_after
        .map(|after| {
            origin
                .checked_add(after)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    let invalidate_when = schedule
        .invalidate_after
        .map(|after| {
            origin
                .checked_add(after)
                .ok_or(PilotError::DeadlineOverflow)
        })
        .transpose()?;
    let early_end: Option<SeriesEnd> =
        if owner_cutoff.is_some_and(|cutoff: Instant| Instant::now() >= cutoff) {
            current_series_end(&mut prepared.control, deadline)
        } else {
            None
        };
    let new_receiver = || -> SeriesReceiver {
        let context: Arc<RunClockContext> = Arc::new(RunClockContext { origin });
        SeriesReceiver::new(
            context,
            prepared.peer,
            prepared.profile,
            &prepared.source_policy,
        )
    };
    #[cfg(test)]
    let test_clock: Option<fn(&SeriesReport) -> Instant> = prepared.test_done_clock;
    let report: SeriesReport = if let Some(end) = early_end {
        let report: SeriesReport = new_receiver().finish(end, None);
        drop(prepared);
        report
    } else {
        let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .max_blocking_threads(2)
            .build()
            .map_err(|error| PilotError::RuntimeBuild(IoCause::capture(&error)))?;
        let receiver: SeriesReceiver = new_receiver();
        let report: SeriesReport = runtime.block_on(run_series_owned(
            prepared,
            receiver,
            deadline,
            stop_when,
            invalidate_when,
        ));
        drop(runtime);
        report
    };
    #[cfg(not(test))]
    let observed: Instant = Instant::now();
    #[cfg(test)]
    let observed: Instant = test_clock.map_or_else(Instant::now, |read| read(&report));
    Ok(report.complete_at(observed))
}

/// Focused private raw-admission, identity and receiving-transaction controls.
#[cfg(test)]
#[path = "../tests/private/series.rs"]
mod tests;
#[cfg(test)]
pub(super) use tests::mixed_capture_report;
